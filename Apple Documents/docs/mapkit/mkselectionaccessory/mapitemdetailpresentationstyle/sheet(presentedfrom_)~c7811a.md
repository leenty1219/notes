---
title: "sheet(presentedFrom:)"
path: /documentation/mapkit/mkselectionaccessory/mapitemdetailpresentationstyle/sheet(presentedfrom:)
url: https://developer.apple.com/documentation/mapkit/mkselectionaccessory/mapitemdetailpresentationstyle/sheet(presentedfrom:)
kind: method
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# sheet(presentedFrom:)

*Type Method*

Show map item detail by presenting a sheet.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
class func sheet(presentedFrom viewController: UIViewController) -> MKSelectionAccessory.MapItemDetailPresentationStyle
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
class func sheet(presentedFrom viewController: NSViewController) -> MKSelectionAccessory.MapItemDetailPresentationStyle
```
*Platforms: macOS*

## Parameters

- `viewController`: The view controller that will present the sheet.

## See Also

### Creating a presentation style

- [`automatic(presentationViewController:)`](automatic(presentationviewcontroller_)-648ee~fc3f0e.md) — An appropriate presentation style will be chosen automatically.
- [`automatic(presentationViewController:)`](automatic(presentationviewcontroller_)-9t9vt~645a13.md) — An appropriate presentation style will be chosen automatically.
- [`callout`](callout.md) — Show map item detail as an annotation callout on the map.
- [`callout(_:)`](callout(__)~d4d0e5.md) — Show map item detail as an annotation callout on the map
- [`openInMaps`](openinmaps.md) — Display a small “Open in Apple Maps” link.
