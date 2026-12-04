---
title: "Deprecated symbols"
path: /documentation/avfaudio/deprecated-symbols
url: https://developer.apple.com/documentation/avfaudio/deprecated-symbols
kind: collectionGroup
module: AVFAudio
---

# Deprecated symbols

*API Collection*

Review unsupported symbols and their replacements.

## Topics

### Activating an audio session

- [`setActive(_:withFlags:)`](avaudiosession/setactive(__withflags_)~81b54a.md) — Activates or deactivates your app’s audio session; provides flags for use by other audio sessions. *(deprecated)*

### Requesting permission to record

- [`recordPermission`](avaudiosession/recordpermission-swift.property.md) — The current recording permission status. *(deprecated)*
- [`requestRecordPermission(_:)`](avaudiosession/requestrecordpermission(__)~94d0ae.md) — Requests the user’s permission to record audio. *(deprecated)*

### Inspecting audio hardware

- [`currentHardwareInputNumberOfChannels`](avaudiosession/currenthardwareinputnumberofchannels.md) — The number of audio hardware input channels. *(deprecated)*
- [`currentHardwareOutputNumberOfChannels`](avaudiosession/currenthardwareoutputnumberofchannels.md) — The number of audio hardware output channels. *(deprecated)*
- [`currentHardwareSampleRate`](avaudiosession/currenthardwaresamplerate.md) — The audio hardware sample rate, in hertz. *(deprecated)*
- [`inputIsAvailable`](avaudiosession/inputisavailable.md) — A Boolean value that indicates whether a hardware audio input path is available. *(deprecated)*
- [`preferredHardwareSampleRate`](avaudiosession/preferredhardwaresamplerate.md) — The preferred hardware sample rate, in hertz. *(deprecated)*
- [`setPreferredHardwareSampleRate(_:)`](avaudiosession/setpreferredhardwaresamplerate(__)~253f43.md) — Sets the preferred hardware sample rate for input and output. *(deprecated)*

### Responding to audio session changes

- [`delegate`](avaudiosession/delegate.md) — The delegate object for the audio session. *(deprecated)*
- [`AVAudioSessionDelegate`](avaudiosessiondelegate.md) — A protocol that defines responses to changes in state for the audio session. *(deprecated)*

### Handling audio session interruptions

- [`AVAudioSessionInterruptionFlags_ShouldResume`](avaudiosessioninterruptionflags_shouldresume.md) — Indicates that your audio session is active and ready for use. *(deprecated)*
