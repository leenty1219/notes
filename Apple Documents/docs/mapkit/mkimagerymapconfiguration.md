---
title: "MKImageryMapConfiguration"
path: /documentation/mapkit/mkimagerymapconfiguration
url: https://developer.apple.com/documentation/mapkit/mkimagerymapconfiguration
kind: class
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# MKImageryMapConfiguration

*Class*

The class that represents an imagery-based map presentation, such as one using satellite imagery.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class MKImageryMapConfiguration
```

## Topics

### Creating a map imagery configuration

- [`init()`](mkimagerymapconfiguration/init().md) — Creates a new imagery based map configuration.
- [`init(elevationStyle:)`](mkimagerymapconfiguration/init(elevationstyle_)~752126.md) — Creates a new imagery based map configuration with the specified elevation style.

## Relationships

### Inherits From

- [`MKMapConfiguration`](mkmapconfiguration.md) — An abstract class that represents the shared elements of map configurations.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Configuring the map appearance

- [`preferredConfiguration`](mkmapview/preferredconfiguration.md) — The characteristics of the map view, including the map type and features the map displays.
- [`pitchButtonVisibility`](mkmapview/pitchbuttonvisibility.md) — A value that indicates whether the map’s pitch button is visible.
- [`showsUserTrackingButton`](mkmapview/showsusertrackingbutton.md) — A Boolean value that indicates whether the map displays the user tracking button.
- [`MKMapConfiguration`](mkmapconfiguration.md) — An abstract class that represents the shared elements of map configurations.
- [`MKStandardMapConfiguration`](mkstandardmapconfiguration.md) — The class that represents the default map presentation, which is a street map that shows the position of all roads and some road names.
- [`MKHybridMapConfiguration`](mkhybridmapconfiguration.md) — The class that represents a satellite image of the area with road and road name information layers on top.
