---
title: "NSSecureCoding"
path: /documentation/foundation/nssecurecoding
url: https://developer.apple.com/documentation/foundation/nssecurecoding
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSSecureCoding

*Protocol*

A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSSecureCoding : NSCoding
```

## Overview

Historically, many classes decoded instances of themselves like this:

**Swift**

```swift
if let object = decoder.decodeObjectForKey("myKey") as MyClass {
    // ...succeeds...
} else {
    // ...fail...
}
```

**Objective-C**

```objc
id obj = [decoder decodeObjectForKey:@"myKey"];
if (![obj isKindOfClass:[MyClass class]]) { /* ...fail... */ }
```

This technique is potentially unsafe because by the time you can verify the class type, the object has already been constructed, and if this is part of a collection class, potentially inserted into an object graph.

In order to conform to [`NSSecureCoding`](nssecurecoding.md):

- An object that does not override [`init(coder:)`](nscoding/init(coder_)~4dd5ba.md) can conform to `NSSecureCoding` without any changes (assuming that it is a subclass of another class that conforms).
- An object that does override [`init(coder:)`](nscoding/init(coder_)~4dd5ba.md) must decode any enclosed objects using the [`decodeObjectOfClass:forKey:`](nscoder/decodeobjectofclass_forkey_~1ebda7.md) method. For example:

**Swift**

```swift
  let obj = decoder.decodeObject(of:MyClass.self, forKey: "myKey")
```

**Objective-C**

```objc
  id obj = [decoder decodeObjectOfClass:[MyClass class]
              forKey:@"myKey"];
```

In addition, the class must override the getter for its [`supportsSecureCoding`](nssecurecoding/supportssecurecoding.md) property to return [`true`](../swift/true.md).

For more information about how this relates to the NSXPC API, see [Creating XPC Services](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingXPCServices.html#//apple_ref/doc/uid/10000172i-SW6) in [Daemons and Services Programming Guide](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/Introduction.html#//apple_ref/doc/uid/10000172i).

## Topics

### Checking for Secure Coding

- [`supportsSecureCoding`](nssecurecoding/supportssecurecoding.md) — A Boolean value that indicates whether or not the class supports secure coding.

## Relationships

### Inherits From

- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.

### Conforming Types

- [`CachedURLResponse`](cachedurlresponse.md) — A cached response to a URL request.
- [`Dimension`](dimension.md) — An abstract class representing a dimensional unit of measure.
- [`FileHandle`](filehandle.md) — An object-oriented wrapper for a file descriptor.
- [`FileWrapper`](filewrapper.md) — A representation of a node (a file, directory, or symbolic link) in the file system.
- [`HTTPURLResponse`](httpurlresponse.md) — The metadata associated with the response to an HTTP protocol URL load request.
- [`ISO8601DateFormatter`](iso8601dateformatter.md) — A formatter that converts between dates and their ISO 8601 string representations.
- [`MeasurementFormatter`](measurementformatter.md) — A formatter that provides localized representations of units and measurements.
- [`NSAffineTransform`](nsaffinetransform.md) — A graphics coordinate transformation.
- [`NSAppleEventDescriptor`](nsappleeventdescriptor.md) — A wrapper for the Apple event descriptor data type.
- [`NSArray`](nsarray.md) — A static ordered collection of objects.
- [`NSAttributedString`](nsattributedstring.md) — A string of text that manages data, layout, and stylistic information for ranges of characters to support rendering.
- [`NSCalendar`](nscalendar.md) — A definition of the relationships between calendar units and absolute points in time, providing features for calculation and comparison of dates.
- [`NSCharacterSet`](nscharacterset.md) — An object representing a fixed set of Unicode character values for use in search operations.
- [`NSComparisonPredicate`](nscomparisonpredicate.md) — A specialized predicate for comparing expressions.
- [`NSCompoundPredicate`](nscompoundpredicate.md) — A specialized predicate that evaluates logical combinations of other predicates.
- [`NSCountedSet`](nscountedset.md) — A mutable, unordered collection of distinct objects that may appear more than once in the collection.
- [`NSData`](nsdata.md) — A static byte buffer in memory.
- [`NSDataDetector`](nsdatadetector.md) — A specialized regular expression object that matches natural language text for predefined data patterns.
- [`NSDate`](nsdate.md) — A representation of a specific point in time, independent of any calendar or time zone.
- [`NSDateComponents`](nsdatecomponents.md) — An object that specifies a date or time in terms of units (such as year, month, day, hour, and minute) to be evaluated in a calendar system and time zone.
- [`NSDateInterval`](nsdateinterval.md) — An object representing the span of time between a specific start date and end date.
- [`NSDecimalNumber`](nsdecimalnumber.md) — An object for representing and performing arithmetic on base-10 numbers.
- [`NSDictionary`](nsdictionary.md) — A static collection of objects associated with unique keys.
- [`NSError`](nserror.md) — Information about an error condition including a domain, a domain-specific error code, and application-specific information.
- [`NSException`](nsexception.md) — An object that represents a special condition that interrupts the normal flow of program execution.
- [`NSExpression`](nsexpression.md) — An expression for use in a comparison predicate.
- [`NSExtensionItem`](nsextensionitem.md) — An immutable collection of values representing different aspects of an item for an extension to act upon.
- [`NSFileSecurity`](nsfilesecurity.md) — A stub class that encapsulates security information about a file.
- [`NSHashTable`](nshashtable.md) — A collection similar to a set, but with broader range of available memory semantics.
- [`NSIndexPath`](nsindexpath.md) — A list of indexes that together represent the path to a specific location in a tree of nested arrays.
- [`NSIndexSet`](nsindexset.md) — An immutable collection of unique integer values that represent indexes in another collection.
- [`NSLocale`](nslocale.md) — Information about linguistic, cultural, and technological conventions for use in formatting data for presentation.
- [`NSMapTable`](nsmaptable.md) — A collection similar to a dictionary, but with a broader range of available memory semantics.
- [`NSMeasurement`](nsmeasurement.md) — A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.
- [`NSMutableArray`](nsmutablearray.md) — A dynamic ordered collection of objects.
- [`NSMutableAttributedString`](nsmutableattributedstring.md) — A mutable string with associated attributes (such as visual style, hyperlinks, or accessibility data) for portions of its text.
- [`NSMutableCharacterSet`](nsmutablecharacterset.md) — An object representing a mutable set of Unicode character values for use in search operations.
- [`NSMutableData`](nsmutabledata.md) — An object representing a dynamic byte buffer in memory.
- [`NSMutableDictionary`](nsmutabledictionary.md) — A dynamic collection of objects associated with unique keys.
- [`NSMutableIndexSet`](nsmutableindexset.md) — A mutable collection of unique integer values that represent indexes in another collection.
- [`NSMutableOrderedSet`](nsmutableorderedset.md) — A dynamic, ordered collection of unique objects.
- [`NSMutableSet`](nsmutableset.md) — A dynamic unordered collection of unique objects.
- [`NSMutableString`](nsmutablestring.md) — A dynamic plain-text Unicode string object.
- [`NSMutableURLRequest`](nsmutableurlrequest.md) — A mutable URL load request that is independent of protocol or URL scheme.
- [`NSNull`](nsnull.md) — A singleton object used to represent null values in collection objects that don’t allow `nil` values.
- [`NSNumber`](nsnumber.md) — An object wrapper for primitive scalar numeric values.
- [`NSOrderedSet`](nsorderedset.md) — A static, ordered collection of unique objects.
- [`NSOrthography`](nsorthography.md) — A description of the linguistic content of natural language text, typically used for spelling and grammar checking.
- [`NSPersonNameComponents`](nspersonnamecomponents.md) — An object that manages the separate parts of a person’s name to allow locale-aware formatting.
- [`NSPointerArray`](nspointerarray.md) — A collection similar to an array, but with a broader range of available memory semantics.
- [`NSPredicate`](nspredicate.md) — A definition of logical conditions for constraining a search for a fetch or for in-memory filtering.
- [`NSPurgeableData`](nspurgeabledata.md) — A mutable data object containing bytes that can be discarded when they’re no longer needed.
- [`NSRegularExpression`](nsregularexpression.md) — An immutable representation of a compiled regular expression that you apply to Unicode strings.
- [`NSSet`](nsset.md) — A static, unordered collection of unique objects.
- [`NSSortDescriptor`](nssortdescriptor.md) — An immutable description of how to order a collection of objects according to a property common to all the objects.
- [`NSString`](nsstring.md) — A static, plain-text Unicode string object.
- [`NSTextCheckingResult`](nstextcheckingresult.md) — An occurrence of textual content found during the analysis of a block of text, such as when matching a regular expression.
- [`NSTimeZone`](nstimezone.md) — Information about standard time conventions associated with a specific geopolitical region.
- [`NSURL`](nsurl.md) — An object that represents the location of a resource, such as an item on a remote server or the path to a local file.
- [`NSURLQueryItem`](nsurlqueryitem.md) — An object representing a single name/value pair for an item in the query portion of a URL.
- [`NSURLRequest`](nsurlrequest.md) — A URL load request that is independent of protocol or URL scheme.
- [`NSUUID`](nsuuid.md) — A universally unique value that can be used to identify types, interfaces, and other items.
- [`NSValue`](nsvalue.md) — A simple container for a single C or Objective-C data item.
- [`NSXPCListenerEndpoint`](nsxpclistenerendpoint.md) — An object that names a specific XPC listener.
- [`URLAuthenticationChallenge`](urlauthenticationchallenge.md) — A challenge from a server requiring authentication from the client.
- [`URLCredential`](urlcredential.md) — `A`n authentication credential consisting of information specific to the type of credential and the type of persistent storage to use, if any.
- [`URLProtectionSpace`](urlprotectionspace.md) — A server or an area on a server, commonly referred to as a realm, that requires authentication.
- [`URLResponse`](urlresponse.md) — The metadata associated with the response to a URL load request, independent of protocol and URL scheme.
- [`Unit`](unit.md) — An abstract class representing a unit of measure.
- [`UnitAcceleration`](unitacceleration.md) — A unit of measure for acceleration.
- [`UnitAngle`](unitangle.md) — A unit of measure for planar angle and rotation.
- [`UnitArea`](unitarea.md) — A unit of measure for area.
- [`UnitConcentrationMass`](unitconcentrationmass.md) — A unit of measure for concentration of mass.
- [`UnitConverterLinear`](unitconverterlinear.md) — A description of how to convert between units using a linear equation.
- [`UnitDispersion`](unitdispersion.md) — A unit of measure for specific quantities of dispersion.
- [`UnitDuration`](unitduration.md) — A unit of measure for a duration of time.
- [`UnitElectricCharge`](unitelectriccharge.md) — A unit of measure for electric charge.
- [`UnitElectricCurrent`](unitelectriccurrent.md) — A unit of measure for electric current.
- [`UnitElectricPotentialDifference`](unitelectricpotentialdifference.md) — A unit of measure for electric potential difference.
- [`UnitElectricResistance`](unitelectricresistance.md) — A unit of measure for electric resistance.
- [`UnitEnergy`](unitenergy.md) — A unit of measure for energy.
- [`UnitEnergy.EnergyKit`](unitenergy/energykit.md)
- [`UnitFrequency`](unitfrequency.md) — A unit of measure for frequency.
- [`UnitFuelEfficiency`](unitfuelefficiency.md) — A unit of measure for fuel efficiency.
- [`UnitIlluminance`](unitilluminance.md) — A unit of measure for illuminance.
- [`UnitInformationStorage`](unitinformationstorage.md) — A unit of measure for quantities of information.
- [`UnitLength`](unitlength.md) — A unit of measure for length.
- [`UnitMass`](unitmass.md) — A unit of measure for mass.
- [`UnitPower`](unitpower.md) — A unit of measure for power.
- [`UnitPressure`](unitpressure.md) — A unit of measure for pressure.
- [`UnitSpeed`](unitspeed.md) — A unit of measure for speed.
- [`UnitTemperature`](unittemperature.md) — A unit of measure for temperature.
- [`UnitVolume`](unitvolume.md) — A unit of measure for volume.

## See Also

### Adopting Codability

- [Encoding and Decoding Custom Types](encoding-and-decoding-custom-types.md) — Make your data types encodable and decodable for compatibility with external representations such as JSON.
- [`Codable`](../swift/codable.md) — A type that can convert itself into and out of an external representation.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
