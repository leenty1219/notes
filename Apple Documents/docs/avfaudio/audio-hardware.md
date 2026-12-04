---
title: "Audio hardware"
path: /documentation/avfaudio/audio-hardware
url: https://developer.apple.com/documentation/avfaudio/audio-hardware
kind: collectionGroup
module: AVFAudio
---

# Audio hardware

*API Collection*

Inspect and configure audio device settings including input gain, sample rate, and channel counts.

## Topics

### Configuring sample rate

- [`sampleRate`](avaudiosession/samplerate.md) — The current audio sample rate, in hertz.
- [`preferredSampleRate`](avaudiosession/preferredsamplerate.md) — The preferred sample rate, in hertz.
- [`setPreferredSampleRate(_:)`](avaudiosession/setpreferredsamplerate(__)~9cee75.md) — Sets the preferred sample rate for audio input and output.

### Setting input gain

- [`inputGain`](avaudiosession/inputgain.md) — The gain applied to inputs associated with the session.
- [`isInputGainSettable`](avaudiosession/isinputgainsettable.md) — A Boolean value that indicates whether you can set the input gain.
- [`setInputGain(_:)`](avaudiosession/setinputgain(__)~a5104d.md) — Changes the input gain to the specified value.

### Configuring I/O buffer duration

- [`ioBufferDuration`](avaudiosession/iobufferduration.md) — The current I/O buffer duration, in seconds.
- [`preferredIOBufferDuration`](avaudiosession/preferrediobufferduration.md) — The preferred I/O buffer duration, in seconds.
- [`setPreferredIOBufferDuration(_:)`](avaudiosession/setpreferrediobufferduration(__)~2ca6ac.md) — Sets the preferred audio I/O buffer duration.

### Inspecting latency

- [`inputLatency`](avaudiosession/inputlatency.md) — The latency for audio input, in seconds.
- [`outputLatency`](avaudiosession/outputlatency.md) — The latency for audio output, in seconds.

### Inspecting output volume

- [`outputVolume`](avaudiosession/outputvolume.md) — The systemwide output volume set by the user.

### Setting the number of input channels

- [`preferredInputNumberOfChannels`](avaudiosession/preferredinputnumberofchannels.md) — The preferred number of input channels for the current route.
- [`setPreferredInputNumberOfChannels(_:)`](avaudiosession/setpreferredinputnumberofchannels(__)~5c8dc5.md) — Sets the preferred number of input channels for the current route.
- [`inputNumberOfChannels`](avaudiosession/inputnumberofchannels.md) — The number of audio input channels for the current route.
- [`maximumInputNumberOfChannels`](avaudiosession/maximuminputnumberofchannels.md) — The maximum number of input channels available for the current audio route.

### Setting the number of output channels

- [`preferredOutputNumberOfChannels`](avaudiosession/preferredoutputnumberofchannels.md) — The preferred number of output channels for the current route.
- [`setPreferredOutputNumberOfChannels(_:)`](avaudiosession/setpreferredoutputnumberofchannels(__)~c2e3ae.md) — Sets the preferred number of output channels for the current route.
- [`outputNumberOfChannels`](avaudiosession/outputnumberofchannels.md) — The number of audio output channels.
- [`maximumOutputNumberOfChannels`](avaudiosession/maximumoutputnumberofchannels.md) — The maximum number of output channels available for the current audio route.

### Configuring multichannel support

- [`supportsMultichannelContent`](avaudiosession/supportsmultichannelcontent.md) — A Boolean value that indicates whether your app supplies multichannel audio content.
- [`setSupportsMultichannelContent(_:)`](avaudiosession/setsupportsmultichannelcontent(__)~1539c3.md) — Sets whether your app supplies multichannel audio content.
