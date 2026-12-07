---
title: "automaticWithPresentationViewController:"
path: /documentation/mapkit/mkmapitemdetailselectionaccessorypresentationstyle/automaticwithpresentationviewcontroller:
url: https://developer.apple.com/documentation/mapkit/mkmapitemdetailselectionaccessorypresentationstyle/automaticwithpresentationviewcontroller:
kind: method
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# automaticWithPresentationViewController:

*Type Method*

An appropriate presentation style will be chosen automatically.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
+ (MKMapItemDetailSelectionAccessoryPresentationStyle *) automaticWithPresentationViewController:(UIViewController *) presentationViewController;
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```occ
+ (MKMapItemDetailSelectionAccessoryPresentationStyle *) automaticWithPresentationViewController:(NSViewController *) presentationViewController;
```
*Platforms: macOS*

## Parameters

- `presentationViewController`: Supplying a non-nil presentationViewController will enable sheet presentation, if appropriate.

## See Also

### Creating a presentation style

- [`callout`](../mkselectionaccessory/mapitemdetailpresentationstyle/callout.md) — Show map item detail as an annotation callout on the map.
- [`calloutWithCalloutStyle:`](calloutwithcalloutstyle_~40701f.md) — Show map item detail as an annotation callout on the map
- [`openInMaps`](../mkselectionaccessory/mapitemdetailpresentationstyle/openinmaps.md) — Display a small “Open in Apple Maps” link.
- [`sheet(presentedFrom:)`](../mkselectionaccessory/mapitemdetailpresentationstyle/sheet(presentedfrom_)~c7811a.md) — Show map item detail by presenting a sheet.
