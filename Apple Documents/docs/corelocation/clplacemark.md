---
title: "CLPlacemark"
path: /documentation/corelocation/clplacemark
url: https://developer.apple.com/documentation/corelocation/clplacemark
kind: class
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# CLPlacemark

*Class*

A user-friendly description of a geographic coordinate, often containing the name of the place, its address, and other relevant information.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
class CLPlacemark
```

## Mentioned in

- [Converting between coordinates and user-friendly place names](converting-between-coordinates-and-user-friendly-place-names.md)
- [Converting a user’s location to a descriptive placemark](converting-a-user-s-location-to-a-descriptive-placemark.md)

## Overview

A `CLPlacemark` object stores placemark data for a given latitude and longitude. Placemark data includes information such as the country or region, state, city, and street address associated with the specified coordinate. It can also include points of interest and geographically related data.

When you reverse geocode a geographic coordinate using a [`CLGeocoder`](clgeocoder.md) object, you receive a [`CLPlacemark`](clplacemark.md) object containing the descriptive information for that location. You can also create [`CLPlacemark`](clplacemark.md) object and fill it with address information yourself, which you might do when you want to determine the geographic coordinate associated with the location.

## Topics

### Creating a placemark object

- [`init(placemark:)`](clplacemark/init(placemark_)~989517.md) — Initializes and returns a placemark object from another placemark object. *(deprecated)*

### Getting the placemark’s location

- [`location`](clplacemark/location.md) — The location object containing latitude and longitude information. *(deprecated)*
- [`region`](clplacemark/region.md) — The geographic region associated with the placemark. *(deprecated)*

### Getting the placemark name

- [`name`](clplacemark/name.md) — The name of the placemark. *(deprecated)*

### Getting the placemark details

- [`thoroughfare`](clplacemark/thoroughfare.md) — The street address associated with the placemark. *(deprecated)*
- [`subThoroughfare`](clplacemark/subthoroughfare.md) — Additional street-level information for the placemark. *(deprecated)*
- [`locality`](clplacemark/locality.md) — The city associated with the placemark. *(deprecated)*
- [`subLocality`](clplacemark/sublocality.md) — Additional city-level information for the placemark. *(deprecated)*
- [`administrativeArea`](clplacemark/administrativearea.md) — The state or province associated with the placemark. *(deprecated)*
- [`subAdministrativeArea`](clplacemark/subadministrativearea.md) — Additional administrative area information for the placemark. *(deprecated)*
- [`postalCode`](clplacemark/postalcode.md) — The postal code associated with the placemark. *(deprecated)*

### Getting the placemark’s country

- [`isoCountryCode`](clplacemark/isocountrycode.md) — The abbreviated country or region name. *(deprecated)*
- [`country`](clplacemark/country.md) — The name of the country or region associated with the placemark. *(deprecated)*

### Getting the associated contact details

- [`postalAddress`](clplacemark/postaladdress.md) — The postal address associated with the location, formatted for use with the Contacts framework. *(deprecated)*
- [`addressDictionary`](clplacemark/addressdictionary.md) — A dictionary containing the Address Book keys and values for the placemark. *(deprecated)*

### Getting landscape information

- [`inlandWater`](clplacemark/inlandwater.md) — The name of the inland water body associated with the placemark. *(deprecated)*
- [`ocean`](clplacemark/ocean.md) — The name of the ocean associated with the placemark. *(deprecated)*

### Getting points of interest

- [`areasOfInterest`](clplacemark/areasofinterest.md) — The relevant areas of interest associated with the placemark. *(deprecated)*

### Getting the placemark’s time zone

- [`timeZone`](clplacemark/timezone.md) — The time zone associated with the placemark. *(deprecated)*

### Type Aliases

- [`CLPlacemark.Specification`](clplacemark/specification.md) *(deprecated)*
- [`CLPlacemark.UnwrappedType`](clplacemark/unwrappedtype.md) *(deprecated)*
- [`CLPlacemark.ValueType`](clplacemark/valuetype.md) *(deprecated)*

### Type Properties

- [`defaultResolverSpecification`](clplacemark/defaultresolverspecification.md)

### Initializers

- [`init(coder:)`](clplacemark/init(coder_)~4dd5ba.md) *(deprecated)*
- [`init(location:name:postalAddress:)`](clplacemark/init(location_name_postaladdress_)~fef8d1.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`DisplayRepresentable`](../appintents/displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`InstanceDisplayRepresentable`](../appintents/instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`IntentValueConvertible`](../appintents/intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](../appintents/intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TypeDisplayRepresentable`](../appintents/typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.

## See Also

### Geocoding

- [Converting between coordinates and user-friendly place names](converting-between-coordinates-and-user-friendly-place-names.md) — Convert between a latitude and longitude pair and a more user-friendly description of that location.
- [Converting a user’s location to a descriptive placemark](converting-a-user-s-location-to-a-descriptive-placemark.md) — Transform the user’s location that displays on a map into an informative textual description by reverse geocoding.
- [`CLGeocoder`](clgeocoder.md) — An interface for converting between geographic coordinates and place names. *(deprecated)*
