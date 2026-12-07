---
title: "MKSelectionAccessory.MapItemDetailPresentationStyle.CalloutStyle"
path: /documentation/mapkit/mkselectionaccessory/mapitemdetailpresentationstyle/calloutstyle
url: https://developer.apple.com/documentation/mapkit/mkselectionaccessory/mapitemdetailpresentationstyle/calloutstyle
kind: enum
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# MKSelectionAccessory.MapItemDetailPresentationStyle.CalloutStyle

*Enumeration*

The style to use for a map item detail callout presentation.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
enum CalloutStyle
```

## Overview

In Swift, use [`MKSelectionAccessory.MapItemDetailPresentationStyle.CalloutStyle.full`](calloutstyle/full.md) for map views on iPadOS and macOS. Use a sheet presentation to display full detail place information on iOS.

In Objective-C, use [`MKSelectionAccessory.MapItemDetailPresentationStyle.CalloutStyle.full`](calloutstyle/full.md) for map views on iPadOS and macOS. Use a sheet presentation to display full detail place information on iOS.

## Topics

### Enumeration Cases

- [`MKSelectionAccessory.MapItemDetailPresentationStyle.CalloutStyle.automatic`](calloutstyle/automatic.md) — A value that allows the framework to choose an appropriate callout style automatically.
- [`MKSelectionAccessory.MapItemDetailPresentationStyle.CalloutStyle.compact`](calloutstyle/compact.md) — A compact, space-saving callout style.
- [`MKSelectionAccessory.MapItemDetailPresentationStyle.CalloutStyle.full`](calloutstyle/full.md) — A rich, detailed callout style that is suitable for large map views.

### Initializers

- [`init(rawValue:)`](calloutstyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Place information

- [`MKMapItemDetailViewControllerDelegate`](../../mkmapitemdetailviewcontrollerdelegate.md) — The methods that you use to receive events from an associated map view controller.
- [`MKMapItemDetailViewController`](../../mkmapitemdetailviewcontroller.md) — An object that displays detailed information about a map item.
- [`MKSelectionAccessory.MapItemDetailPresentationStyle`](../mapitemdetailpresentationstyle.md) — The type of map item detail accessory presentation to use.
- [`MKSelectionAccessory`](../../mkselectionaccessory.md) — The type of accessory to display for a selected annotation.
