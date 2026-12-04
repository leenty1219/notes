---
title: "isInputGainSettable"
path: /documentation/avfaudio/avaudiosession/isinputgainsettable
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/isinputgainsettable
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# isInputGainSettable

*Instance Property*

A Boolean value that indicates whether you can set the input gain.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
var isInputGainSettable: Bool { get }
```

## Return Value

Returns [`true`](../../swift/true.md) if the device allows input gain to be changed, otherwise [`false`](../../swift/false.md).

## Discussion

Not all devices support variable gain; check this property before attempting to set the input gain.

## See Also

### Setting input gain

- [`inputGain`](inputgain.md) — The gain applied to inputs associated with the session.
- [`setInputGain(_:)`](setinputgain(__)~a5104d.md) — Changes the input gain to the specified value.
