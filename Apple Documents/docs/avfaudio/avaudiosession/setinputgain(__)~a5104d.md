---
title: "setInputGain(_:)"
path: /documentation/avfaudio/avaudiosession/setinputgain(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/setinputgain(_:)
kind: method
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# setInputGain(_:)

*Instance Method*

Changes the input gain to the specified value.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
func setInputGain(_ gain: Float) throws
```

## Parameters

- `gain`: The new gain value, which must be in the range `0.0` to `1.0`, where `0.0` represents the lowest gain setting and `1.0` represents the highest gain setting.

## Discussion

Before calling this method, check the value in the [`isInputGainSettable`](isinputgainsettable.md) property to make sure the input gain level is settable for the current inputs.

## See Also

### Setting input gain

- [`inputGain`](inputgain.md) — The gain applied to inputs associated with the session.
- [`isInputGainSettable`](isinputgainsettable.md) — A Boolean value that indicates whether you can set the input gain.
