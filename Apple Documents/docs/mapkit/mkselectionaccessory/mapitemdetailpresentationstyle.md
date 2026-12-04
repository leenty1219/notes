---
title: "MKSelectionAccessory.MapItemDetailPresentationStyle"
path: /documentation/mapkit/mkselectionaccessory/mapitemdetailpresentationstyle
url: https://developer.apple.com/documentation/mapkit/mkselectionaccessory/mapitemdetailpresentationstyle
kind: class
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# MKSelectionAccessory.MapItemDetailPresentationStyle

*Class*

The type of map item detail accessory presentation to use.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
class MapItemDetailPresentationStyle
```

## Topics

### Creating a presentation style

- [`automatic(presentationViewController:)`](mapitemdetailpresentationstyle/automatic(presentationviewcontroller_)-648ee~fc3f0e.md) — An appropriate presentation style will be chosen automatically.
- [`automatic(presentationViewController:)`](mapitemdetailpresentationstyle/automatic(presentationviewcontroller_)-9t9vt~645a13.md) — An appropriate presentation style will be chosen automatically.
- [`callout`](mapitemdetailpresentationstyle/callout.md) — Show map item detail as an annotation callout on the map.
- [`callout(_:)`](mapitemdetailpresentationstyle/callout(__)~d4d0e5.md) — Show map item detail as an annotation callout on the map
- [`openInMaps`](mapitemdetailpresentationstyle/openinmaps.md) — Display a small “Open in Apple Maps” link.
- [`sheet(presentedFrom:)`](mapitemdetailpresentationstyle/sheet(presentedfrom_)~c7811a.md) — Show map item detail by presenting a sheet.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Place information

- [`MKMapItemDetailViewControllerDelegate`](../mkmapitemdetailviewcontrollerdelegate.md) — The methods that you use to receive events from an associated map view controller.
- [`MKMapItemDetailViewController`](../mkmapitemdetailviewcontroller.md) — An object that displays detailed information about a map item.
- [`MKSelectionAccessory`](../mkselectionaccessory.md) — The type of accessory to display for a selected annotation.
- [`MKSelectionAccessory.MapItemDetailPresentationStyle.CalloutStyle`](mapitemdetailpresentationstyle/calloutstyle.md) — The style to use for a map item detail callout presentation.
