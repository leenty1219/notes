---
title: "callout(_:)"
path: /documentation/mapkit/mkselectionaccessory/mapitemdetailpresentationstyle/callout(_:)
url: https://developer.apple.com/documentation/mapkit/mkselectionaccessory/mapitemdetailpresentationstyle/callout(_:)
kind: method
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# callout(_:)

*Type Method*

Show map item detail as an annotation callout on the map

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
static func callout(_ style: MKSelectionAccessory.MapItemDetailPresentationStyle.CalloutStyle = .automatic) -> MKSelectionAccessory.MapItemDetailPresentationStyle
```

## Parameters

- `style`: The callout style to use.

## See Also

### Creating a presentation style

- [`automatic(presentationViewController:)`](automatic(presentationviewcontroller_)-648ee~fc3f0e.md) — An appropriate presentation style will be chosen automatically.
- [`automatic(presentationViewController:)`](automatic(presentationviewcontroller_)-9t9vt~645a13.md) — An appropriate presentation style will be chosen automatically.
- [`callout`](callout.md) — Show map item detail as an annotation callout on the map.
- [`openInMaps`](openinmaps.md) — Display a small “Open in Apple Maps” link.
- [`sheet(presentedFrom:)`](sheet(presentedfrom_)~c7811a.md) — Show map item detail by presenting a sheet.
