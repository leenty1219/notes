---
title: "MKMapItemDetailViewControllerDelegate"
path: /documentation/mapkit/mkmapitemdetailviewcontrollerdelegate
url: https://developer.apple.com/documentation/mapkit/mkmapitemdetailviewcontrollerdelegate
kind: protocol
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# MKMapItemDetailViewControllerDelegate

*Protocol*

The methods that you use to receive events from an associated map view controller.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
@MainActor protocol MKMapItemDetailViewControllerDelegate : NSObjectProtocol
```

## Topics

### Instance Methods

- [`mapItemDetailViewControllerDidFinish(_:)`](mkmapitemdetailviewcontrollerdelegate/mapitemdetailviewcontrollerdidfinish(__)~7ad876.md) — Informs the delegate when a person dismissed the view controller.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Place information

- [`MKMapItemDetailViewController`](mkmapitemdetailviewcontroller.md) — An object that displays detailed information about a map item.
- [`MKSelectionAccessory.MapItemDetailPresentationStyle`](mkselectionaccessory/mapitemdetailpresentationstyle.md) — The type of map item detail accessory presentation to use.
- [`MKSelectionAccessory`](mkselectionaccessory.md) — The type of accessory to display for a selected annotation.
- [`MKSelectionAccessory.MapItemDetailPresentationStyle.CalloutStyle`](mkselectionaccessory/mapitemdetailpresentationstyle/calloutstyle.md) — The style to use for a map item detail callout presentation.
