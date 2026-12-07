---
title: "automatic(presentationViewController:)"
path: /documentation/mapkit/mkselectionaccessory/mapitemdetailpresentationstyle/automatic(presentationviewcontroller:)-9t9vt
url: https://developer.apple.com/documentation/mapkit/mkselectionaccessory/mapitemdetailpresentationstyle/automatic(presentationviewcontroller:)-9t9vt
kind: method
module: MapKit
platforms: "macOS 15.0+"
---

# automatic(presentationViewController:)

*Type Method*

An appropriate presentation style will be chosen automatically.

**Availability:** macOS 15.0+

```swift
static func automatic(presentationViewController: NSViewController? = nil) -> MKSelectionAccessory.MapItemDetailPresentationStyle
```

## Parameters

- `presentationViewController`: Supplying a non-nil presentationViewController will enable sheet presentation, if appropriate.

## See Also

### Creating a presentation style

- [`automatic(presentationViewController:)`](automatic(presentationviewcontroller_)-648ee~fc3f0e.md) — An appropriate presentation style will be chosen automatically.
- [`callout`](callout.md) — Show map item detail as an annotation callout on the map.
- [`callout(_:)`](callout(__)~d4d0e5.md) — Show map item detail as an annotation callout on the map
- [`openInMaps`](openinmaps.md) — Display a small “Open in Apple Maps” link.
- [`sheet(presentedFrom:)`](sheet(presentedfrom_)~c7811a.md) — Show map item detail by presenting a sheet.
