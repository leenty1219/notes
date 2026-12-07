---
title: "AVCaptureTimecode.SourceType.external"
path: /documentation/avfoundation/avcapturetimecode/sourcetype-swift.enum/external
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecode/sourcetype-swift.enum/external
kind: case
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureTimecode.SourceType.external

*Case*

Synchronizes timecode to an external timecode data stream. Ideal for professional audio and video synchronization with external quarter-frame MIDI or HID timecode hardware.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
case external
```

## See Also

### Source types

- [`AVCaptureTimecode.SourceType.frameCount`](framecount.md) — No internal or external source is adopted. Timecodes are zero-based, sequentially generated frame counts.
- [`AVCaptureTimecode.SourceType.realTimeClock`](realtimeclock.md) — Synchronizes timecode to the system clock for real-time applications. Useful for live events or scenarios requiring alignment with the actual time of day.
