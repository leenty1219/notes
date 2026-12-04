---
title: "calloutWithCalloutStyle:"
path: /documentation/mapkit/mkmapitemdetailselectionaccessorypresentationstyle/calloutwithcalloutstyle:
url: https://developer.apple.com/documentation/mapkit/mkmapitemdetailselectionaccessorypresentationstyle/calloutwithcalloutstyle:
kind: method
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# calloutWithCalloutStyle:

*Type Method*

Show map item detail as an annotation callout on the map

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
+ (MKMapItemDetailSelectionAccessoryPresentationStyle *) calloutWithCalloutStyle:(MKMapItemDetailSelectionAccessoryCalloutStyle) style;
```

## Parameters

- `style`: The callout style to use.

## See Also

### Creating a presentation style

- [`automaticWithPresentationViewController:`](automaticwithpresentationviewcontroller_~e33f21.md) — An appropriate presentation style will be chosen automatically.
- [`callout`](../mkselectionaccessory/mapitemdetailpresentationstyle/callout.md) — Show map item detail as an annotation callout on the map.
- [`openInMaps`](../mkselectionaccessory/mapitemdetailpresentationstyle/openinmaps.md) — Display a small “Open in Apple Maps” link.
- [`sheet(presentedFrom:)`](../mkselectionaccessory/mapitemdetailpresentationstyle/sheet(presentedfrom_)~c7811a.md) — Show map item detail by presenting a sheet.
