---
title: "hasMediaCharacteristic(_:)"
path: /documentation/avfoundation/avmediaselectionoption/hasmediacharacteristic(_:)
url: https://developer.apple.com/documentation/avfoundation/avmediaselectionoption/hasmediacharacteristic(_:)
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# hasMediaCharacteristic(_:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver has media with the given media characteristic.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func hasMediaCharacteristic(_ mediaCharacteristic: AVMediaCharacteristic) -> Bool
```

## Parameters

- `mediaCharacteristic`: The media characteristic of interest, for example, [`visual`](../avmediacharacteristic/visual.md), [`audible`](../avmediacharacteristic/audible.md), or [`legible`](../avmediacharacteristic/legible.md).

## Return Value

[`true`](../../swift/true.md) if the media selection option has media with mediaCharacteristic, otherwise [`false`](../../swift/false.md).

## See Also

### Accessing media information

- [`mediaType`](mediatype.md) — The media type of the media data.
- [`mediaSubTypes`](mediasubtypes.md) — The media sub-types of the media data associated with the option.
