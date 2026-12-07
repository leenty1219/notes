---
title: "isMultichannelAudioModeSupported(_:)"
path: /documentation/avfoundation/avcapturedeviceinput/ismultichannelaudiomodesupported(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceinput/ismultichannelaudiomodesupported(_:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# isMultichannelAudioModeSupported(_:)

*Instance Method*

A Boolean value that indicates whether the input supports the specified multichannel audio mode.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
func isMultichannelAudioModeSupported(_ multichannelAudioMode: AVCaptureMultichannelAudioMode) -> Bool
```

## Parameters

- `multichannelAudioMode`: The multichannel audio mode to test.

## Return Value

[`true`](../../swift/true.md) if the input supports the mode; otherwise, [`false`](../../swift/false.md).

## Discussion

You can only set the [`multichannelAudioMode`](multichannelaudiomode.md) property if the input supports the value.

> **Note**
>
>  Multichannel audio modes aren’t supported when used in with [`AVCaptureMultiCamSession`](../avcapturemulticamsession.md).

## See Also

### Configuring audio properties

- [`multichannelAudioMode`](multichannelaudiomode.md) — The multichannel audio mode to apply when recording audio.
- [`AVCaptureMultichannelAudioMode`](../avcapturemultichannelaudiomode.md) — Constants that indicate the modes of multichannel audio.
- [`isWindNoiseRemovalSupported`](iswindnoiseremovalsupported.md)
- [`isWindNoiseRemovalEnabled`](iswindnoiseremovalenabled.md)
