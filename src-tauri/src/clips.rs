use arboard::{Clipboard, ImageData};
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{ImageFormat, RgbaImage};
use std::{collections::VecDeque, io::Cursor, sync::mpsc, thread, time::Duration};
use tauri::{ipc::Channel, Manager, State};
use windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber;

fn sequence() -> u32 {
    // This read-only Win32 call takes no pointers or handles.
    unsafe { GetClipboardSequenceNumber() }
}

#[derive(serde::Serialize)]
pub struct Clip {
    id: u32,
    text: Option<String>,
    thumbnail: Option<String>,
    removed: Vec<u32>,
}

struct Entry {
    id: u32,
    content: Content,
}

#[derive(PartialEq)]
enum Content {
    Text(String),
    Image(RgbaImage),
}

struct History {
    seen: u32,
    limit: usize,
    rows: VecDeque<Entry>,
    stream: Option<Channel<Clip>>,
}

enum Command {
    Limit(usize),
    Watch(Channel<Clip>),
    Snippet(String),
    Edit(u32, String),
    Copy(u32, Option<String>),
}

type Reply = tokio::sync::oneshot::Sender<Result<(), String>>;
pub struct Clips(mpsc::Sender<(Command, Reply)>);

impl Clips {
    async fn request(&self, command: Command) -> Result<(), String> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.0
            .send((command, tx))
            .map_err(|_| "Clipboard unavailable")?;
        rx.await.map_err(|_| "Clipboard unavailable")?
    }
}

pub fn start(app: &tauri::App) -> std::io::Result<()> {
    let (tx, rx) = mpsc::channel();
    app.manage(Clips(tx));
    let mut history = History {
        seen: sequence(),
        limit: 10,
        rows: VecDeque::new(),
        stream: None,
    };
    // One owner keeps clipboard writes, capture and promotion in order without locking the UI.
    thread::Builder::new()
        .name("clipboard".into())
        .spawn(move || loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok((cmd, reply)) => {
                    let result = match cmd {
                        Command::Limit(limit) => {
                            history.limit = limit;
                            history.rows.truncate(limit);
                            Ok(())
                        }
                        Command::Watch(stream) => {
                            history.rows.clear();
                            history.stream = Some(stream);
                            Ok(())
                        }
                        Command::Snippet(text) => Clipboard::new()
                            .and_then(|mut clipboard| clipboard.set_text(text))
                            .map_err(|err| err.to_string()),
                        Command::Edit(id, text) => {
                            if let Some(Entry {
                                content: Content::Text(value),
                                ..
                            }) = history.rows.iter_mut().find(|row| row.id == id)
                            {
                                *value = text;
                            }
                            Ok(())
                        }
                        Command::Copy(id, text) => copy(&mut history, id, text),
                    };
                    let _ = reply.send(result);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
            // Continuous edits must not postpone clipboard monitoring indefinitely.
            capture(&mut history);
        })?;
    Ok(())
}

fn capture(history: &mut History) {
    let id = sequence();
    if history.stream.is_none() || history.seen == id {
        return;
    }
    match read() {
        Err(arboard::Error::ClipboardOccupied) => return,
        Err(arboard::Error::ContentNotAvailable) => {}
        Err(error) => eprintln!("Clipboard capture failed: {error}"),
        Ok(content) => {
            if sequence() != id {
                return;
            }
            let entry = Entry { id, content };
            if let Some(index) = history
                .rows
                .iter()
                .position(|row| row.content == entry.content)
            {
                promote(history, index);
            } else {
                let mut clip = Clip {
                    id,
                    text: None,
                    thumbnail: None,
                    removed: Vec::new(),
                };
                match &entry.content {
                    Content::Text(text) => clip.text = Some(text.clone()),
                    Content::Image(image) => match thumbnail(image) {
                        Ok(data) => clip.thumbnail = Some(data),
                        Err(err) => {
                            eprintln!("Clipboard thumbnail failed: {err}");
                            history.seen = id;
                            return;
                        }
                    },
                }
                history.rows.push_front(entry);
                history.rows.truncate(history.limit);
                notify(history, clip);
            }
        }
    }
    history.seen = id;
}

fn notify(history: &mut History, clip: Clip) {
    if let Some(stream) = &history.stream {
        if let Err(error) = stream.send(clip) {
            eprintln!("Clipboard delivery failed: {error}");
            history.stream = None;
        }
    }
}

fn promote(history: &mut History, index: usize) {
    history.rows.make_contiguous()[..=index].rotate_right(1);
    let id = history.rows[0].id;
    let mut removed = Vec::new();
    // Inline edits may have made several rows match. Merge only on copy.
    if matches!(history.rows[0].content, Content::Text(_)) {
        for i in (1..history.rows.len()).rev() {
            if history.rows[i].content == history.rows[0].content {
                removed.push(history.rows[i].id);
                history.rows.remove(i);
            }
        }
    }
    notify(
        history,
        Clip {
            id,
            text: None,
            thumbnail: None,
            removed,
        },
    );
}

fn read() -> Result<Content, arboard::Error> {
    let mut clipboard = Clipboard::new()?;
    match clipboard.get_text() {
        Ok(text) if !text.is_empty() => return Ok(Content::Text(text)),
        Ok(_) | Err(arboard::Error::ContentNotAvailable) => {}
        Err(error) => return Err(error),
    }
    let data = clipboard.get_image()?;
    RgbaImage::from_raw(
        data.width as u32,
        data.height as u32,
        data.bytes.into_owned(),
    )
    .map(Content::Image)
    .ok_or(arboard::Error::ConversionFailure)
}

fn thumbnail(image: &RgbaImage) -> image::ImageResult<String> {
    let mut png = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image::imageops::thumbnail(image, 100, 40))
        .write_to(&mut png, ImageFormat::Png)?;
    Ok(STANDARD.encode(png.into_inner()))
}

#[tauri::command]
pub async fn edit_clip(state: State<'_, Clips>, id: u32, text: String) -> Result<(), String> {
    state.request(Command::Edit(id, text)).await
}

#[tauri::command]
pub async fn set_clip_limit(state: State<'_, Clips>, limit: usize) -> Result<(), String> {
    if !matches!(limit, 10 | 15 | 20) {
        return Err("Expected 10, 15 or 20 rows".into());
    }
    state.request(Command::Limit(limit)).await
}

#[tauri::command]
pub async fn watch_clips(state: State<'_, Clips>, stream: Channel<Clip>) -> Result<(), String> {
    state.request(Command::Watch(stream)).await
}

#[tauri::command]
pub async fn copy_snippet(state: State<'_, Clips>, text: String) -> Result<(), String> {
    state.request(Command::Snippet(text)).await
}

#[tauri::command]
pub async fn copy_clip(
    state: State<'_, Clips>,
    id: u32,
    text: Option<String>,
) -> Result<(), String> {
    state.request(Command::Copy(id, text)).await
}

fn copy(history: &mut History, id: u32, text: Option<String>) -> Result<(), String> {
    let index = history
        .rows
        .iter()
        .position(|entry| entry.id == id)
        .ok_or("Clip expired")?;
    let mut clipboard = Clipboard::new().map_err(|err| err.to_string())?;
    match (&mut history.rows[index].content, text) {
        (Content::Image(image), None) => clipboard.set_image(ImageData {
            width: image.width() as usize,
            height: image.height() as usize,
            bytes: image.as_raw().as_slice().into(),
        }),
        (Content::Text(current), Some(value)) => {
            clipboard
                .set_text(value.as_str())
                .map_err(|err| err.to_string())?;
            *current = value;
            Ok(())
        }
        _ => return Err("Clip type mismatch".into()),
    }
    .map_err(|err| err.to_string())?;
    // Consume our own write before allowing the monitor to read again.
    history.seen = sequence();
    promote(history, index);
    Ok(())
}
