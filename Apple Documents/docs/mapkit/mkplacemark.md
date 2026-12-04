---
title: "MKPlacemark"
path: /documentation/mapkit/mkplacemark
url: https://developer.apple.com/documentation/mapkit/mkplacemark
kind: class
module: MapKit
platforms: "iOS 3.0+ (deprecated 26.0), iPadOS 3.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.9+ (deprecated 26.0), tvOS 9.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)"
---

# MKPlacemark

*Class*

A user-friendly description of a location on the map.

**Availability:** iOS 3.0+ (deprecated 26.0), iPadOS 3.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.9+ (deprecated 26.0), tvOS 9.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)

```swift
class MKPlacemark
```

## Overview

Placemark data includes information like the country or region, state, city, and street address associated with the specified coordinate. A placemark is a concrete annotation object and conforms to the [`MKAnnotation`](mkannotation.md) protocol. Because it’s an annotation, you can add a placemark directly to the map view’s list of annotations.

## Topics

### Creating a placemark object

- [`init(coordinate:)`](mkplacemark/init(coordinate_)~370c1a.md) — Creates and returns a placemark object using the specified coordinate. *(deprecated)*
- [`init(coordinate:postalAddress:)`](mkplacemark/init(coordinate_postaladdress_)~098aa4.md) — Creates and returns a placemark object with the specified coordinate and postal address from the user’s Contacts database. *(deprecated)*
- [`init(coordinate:addressDictionary:)`](mkplacemark/init(coordinate_addressdictionary_)~9a423e.md) — Creates and returns a placemark object using the specified coordinate and Address Book dictionary. *(deprecated)*

### Accessing the placemark attributes

- [`countryCode`](mkplacemark/countrycode.md) — The abbreviated country or region name. *(deprecated)*

## Relationships

### Inherits From

- [`CLPlacemark`](../corelocation/clplacemark.md) — A user-friendly description of a geographic coordinate, often containing the name of the place, its address, and other relevant information. *(deprecated)*

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MKAnnotation`](mkannotation.md) — An interface for associating your content with a specific map location.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Shared behavior

- [`MKAnnotation`](mkannotation.md) — An interface for associating your content with a specific map location.
- [`MKAnnotationView`](mkannotationview.md) — The visual representation of one of your annotation objects.
