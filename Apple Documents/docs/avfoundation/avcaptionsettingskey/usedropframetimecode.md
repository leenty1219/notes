---
title: "useDropFrameTimeCode"
path: /documentation/avfoundation/avcaptionsettingskey/usedropframetimecode
url: https://developer.apple.com/documentation/avfoundation/avcaptionsettingskey/usedropframetimecode
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# useDropFrameTimeCode

*Type Property*

A key that identifies whether the system uses drop frame time code.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
static let useDropFrameTimeCode: AVCaptionSettingsKey
```

## Discussion

Some formats, such as SCC, use time code notation to indicate the timing of a caption. Use the property to specify whether the system uses the drop frame time code or non-drop frame time code.

The default is [`false`](../../swift/false.md).

## See Also

### Keys

- [`mediaType`](mediatype.md) — A key that identifies the output media type of a caption conversion operation.
- [`mediaSubType`](mediasubtype.md) — A key that identifies the output media subtype of a caption conversion operation.
- [`timeCodeFrameDuration`](timecodeframeduration.md) — A key that identifies the frame duration that the system uses for the time code.
