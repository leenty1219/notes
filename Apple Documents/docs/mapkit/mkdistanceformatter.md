---
title: "MKDistanceFormatter"
path: /documentation/mapkit/mkdistanceformatter
url: https://developer.apple.com/documentation/mapkit/mkdistanceformatter
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# MKDistanceFormatter

*Class*

A utility object that converts between a geographic distance and a string-based expression of that distance.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
class MKDistanceFormatter
```

## Overview

Use a distance formatter to display distances to the user or to parse user-specified text to obtain a numerical value for a distance. When formatting strings containing distances, a distance formatter object takes into account the user’s locale and language settings. You can also specify a custom locale or custom units for any distances that you format.

## Topics

### Converting distances

- [`string(fromDistance:)`](mkdistanceformatter/string(fromdistance_)~1b6cfd.md) — Creates a string representation of the specified distance.
- [`distance(from:)`](mkdistanceformatter/distance(from_)~ccc13e.md) — Returns the distance value parsed from the specified string.

### Specifying the format

- [`locale`](mkdistanceformatter/locale.md) — The locale to use when formatting strings.
- [`units`](mkdistanceformatter/units-swift.property.md) — The measuring system — imperial or metric — to use for units.
- [`MKDistanceFormatter.Units`](mkdistanceformatter/units-swift.enum.md) — Constants that reflect the type of units to use in the string.
- [`unitStyle`](mkdistanceformatter/unitstyle.md) — The preferred style for units.
- [`MKDistanceFormatter.DistanceUnitStyle`](mkdistanceformatter/distanceunitstyle.md) — Constants that indicate the format style to use for strings.

## Relationships

### Inherits From

- [`Formatter`](../foundation/formatter.md) — An abstract class that declares an interface for objects that create, interpret, and validate the textual representation of values.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Map coordinates

- [`MKCoordinateRegion`](mkcoordinateregion.md) — A rectangular geographic region that centers around a specific latitude and longitude.
- [`MKCoordinateSpan`](mkcoordinatespan.md) — The width and height of a map region.
- [`MKMapRect`](mkmaprect.md) — A rectangular area on a two-dimensional map projection.
- [`MKMapPoint`](mkmappoint.md) — A point on a two-dimensional map projection.
- [`MKMapSize`](mkmapsize.md) — Width and height information on a two-dimensional map projection.
