---
title: "MKStandardMapConfiguration"
path: /documentation/mapkit/mkstandardmapconfiguration
url: https://developer.apple.com/documentation/mapkit/mkstandardmapconfiguration
kind: class
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# MKStandardMapConfiguration

*Class*

The class that represents the default map presentation, which is a street map that shows the position of all roads and some road names.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class MKStandardMapConfiguration
```

## Topics

### Creating a standard map configuration

- [`init()`](mkstandardmapconfiguration/init().md) — Creates a new standard map configuration.
- [`init(elevationStyle:)`](mkstandardmapconfiguration/init(elevationstyle_)~752126.md) — Creates a new standard map configuration with the specified elevation style.
- [`init(elevationStyle:emphasisStyle:)`](mkstandardmapconfiguration/init(elevationstyle_emphasisstyle_)~aa3f16.md) — Creates a standard map configuration with the specified elevation and emphasis styles.
- [`init(emphasisStyle:)`](mkstandardmapconfiguration/init(emphasisstyle_)~58ff59.md) — Creates a standard map configuration with the specified emphasis style.
- [`MKMapConfiguration.ElevationStyle`](mkmapconfiguration/elevationstyle-swift.enum.md) — Values that control the map’s elevation style.
- [`MKStandardMapConfiguration.EmphasisStyle`](mkstandardmapconfiguration/emphasisstyle-swift.enum.md) — Values that control how the framework emphasizes map features.

### Customizing the map display

- [`emphasisStyle`](mkstandardmapconfiguration/emphasisstyle-swift.property.md) — The value that indicates how the framework emphasizes map features.
- [`MKStandardMapConfiguration.EmphasisStyle`](mkstandardmapconfiguration/emphasisstyle-swift.enum.md) — Values that control how the framework emphasizes map features.
- [`pointOfInterestFilter`](mkstandardmapconfiguration/pointofinterestfilter.md) — The filter used to determine the points of interest shown on the map.
- [`showsTraffic`](mkstandardmapconfiguration/showstraffic.md) — A Boolean value that controls whether the map displays traffic conditions.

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
- [`MKHybridMapConfiguration`](mkhybridmapconfiguration.md) — The class that represents a satellite image of the area with road and road name information layers on top.
- [`MKImageryMapConfiguration`](mkimagerymapconfiguration.md) — The class that represents an imagery-based map presentation, such as one using satellite imagery.
