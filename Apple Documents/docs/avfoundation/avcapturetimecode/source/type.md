---
title: "type"
path: /documentation/avfoundation/avcapturetimecode/source/type
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecode/source/type
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# type

*Instance Property*

The type of timecode source.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var type: AVCaptureTimecode.SourceType { get }
```

## Discussion

Indicates the type of timecode source, represented as a value from the `AVCaptureTimecodeSynchronizationSourceType` enum. This helps you identify the source for specific synchronization use cases, such as frame counter, real-time clock, MIDI, or HID.

## See Also

### Inspecting the source

- [`displayName`](displayname.md) — The name of the timecode source.
- [`uuid`](uuid.md) — A unique identifier for the timecode source.
