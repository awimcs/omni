# Offline dictation

The Windows ZIP includes the CPU runtime. Models are separate.

1. Open **Settings > Speech > Manage models**. Download Parakeet V3 (multilingual) or V2 (English). Allow 1.3 GB free during installation. Use **Add local model** for an existing folder.
2. Select the installed model, choose a microphone and enable dictation. Downloading leaves the active model unchanged.
3. Focus a text field. Hold Ctrl+Space to speak and release to insert text. Esc or switching windows cancels recording. Recording stops at 60 seconds. Change the hotkey if it conflicts with another app.

The microphone opens on demand. **Keep microphone active** leaves it open between recordings. **Keep model loaded** reduces latency.

Switch models before deletion. **Delete** removes a managed model folder. **Remove** forgets a linked folder and leaves its files intact.

## Manual installation

Extract the [Parakeet TDT 0.6B v3 INT8 archive](https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8.tar.bz2) or [V2 INT8 archive](https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8.tar.bz2) under `models` beside `omni.exe`. Use `parakeet-v2-int8` for V2. Keep the model README and separate encoder weights when supplied.

```text
omni.exe
runtime/
  sherpa-onnx-c-api.dll
  onnxruntime.dll
  onnxruntime_providers_shared.dll
models/parakeet-v3-int8/
  README.md
  tokens.txt
  encoder.int8.onnx
  encoder.int8.weights  (when included)
  decoder.int8.onnx
  joiner.int8.onnx
```

## Building from source or replacing missing DLLs

Download the [sherpa-onnx 2.0.4 Windows x64 shared MT Release no-TTS archive](https://github.com/k2-fsa/sherpa-onnx/releases/download/v2.0.4/sherpa-onnx-v2.0.4-win-x64-shared-MT-Release-no-tts.tar.bz2). Its SHA-256 is `156c0bc9d11c2e487988af145b1884e52b407930e4fbe5f0ff16fb65c7a639a8`. Extract only the three DLLs listed above from its `lib` directory into `runtime` beside the executable. Never mix versions or download individual DLLs from unofficial sites.

If loading fails, check folder nesting, filenames and runtime version. Elevated apps may reject inserted text.

NVIDIA Parakeet TDT 0.6B [V3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) and [V2](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2) weights are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The sherpa-onnx project exported and quantized these models. Retain the upstream attribution and review the model terms before redistributing it. Omni includes no model weights.
