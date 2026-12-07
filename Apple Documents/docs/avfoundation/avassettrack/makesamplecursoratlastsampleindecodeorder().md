---
title: "makeSampleCursorAtLastSampleInDecodeOrder()"
path: /documentation/avfoundation/avassettrack/makesamplecursoratlastsampleindecodeorder()
url: https://developer.apple.com/documentation/avfoundation/avassettrack/makesamplecursoratlastsampleindecodeorder()
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# makeSampleCursorAtLastSampleInDecodeOrder()

*Instance Method*

Creates a sample cursor and positions it at the track’s last media sample in decode order.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func makeSampleCursorAtLastSampleInDecodeOrder() -> AVSampleCursor?
```

## Return Value

An instance of [`AVSampleCursor`](../avsamplecursor.md).

## See Also

### Creating sample cursors

- [`makeSampleCursor(presentationTimeStamp:)`](makesamplecursor(presentationtimestamp_)~71583f.md) — Creates a sample cursor and positions it at or near the specified presentation timestamp.
- [`makeSampleCursorAtFirstSampleInDecodeOrder()`](makesamplecursoratfirstsampleindecodeorder().md) — Creates a sample cursor and positions it at the track’s first media sample in decode order.
