---
title: "mediaType"
path: /documentation/avfoundation/avcaptionsettingskey/mediatype
url: https://developer.apple.com/documentation/avfoundation/avcaptionsettingskey/mediatype
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# mediaType

*Type Property*

A key that identifies the output media type of a caption conversion operation.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
static let mediaType: AVCaptionSettingsKey
```

## Discussion

This includes the media types [`closedCaption`](../avmediatype/closedcaption.md) or [`subtitle`](../avmediatype/subtitle.md), for example.

## See Also

### Keys

- [`mediaSubType`](mediasubtype.md) — A key that identifies the output media subtype of a caption conversion operation.
- [`timeCodeFrameDuration`](timecodeframeduration.md) — A key that identifies the frame duration that the system uses for the time code.
- [`useDropFrameTimeCode`](usedropframetimecode.md) — A key that identifies whether the system uses drop frame time code.
