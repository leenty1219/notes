---
title: "NSCoding"
path: /documentation/foundation/nscoding
url: https://developer.apple.com/documentation/foundation/nscoding
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCoding

*Protocol*

A protocol that enables an object to be encoded and decoded for archiving and distribution.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSCoding
```

## Overview

The `NSCoding` protocol declares the two methods that a class must implement so that instances of that class can be encoded and decoded. This capability provides the basis for archiving (where objects and other structures are stored on disk) and distribution (where objects are copied to different address spaces).

In keeping with object-oriented design principles, an object being encoded or decoded is responsible for encoding and decoding its instance variables. A coder instructs the object to do so by invoking [`encode(with:)`](nscoding/encode(with_)~108736.md) or [`init(coder:)`](nscoding/init(coder_)~4dd5ba.md). [`encode(with:)`](nscoding/encode(with_)~108736.md) instructs the object to encode its instance variables to the coder provided; an object can receive this method any number of times. [`init(coder:)`](nscoding/init(coder_)~4dd5ba.md) instructs the object to initialize itself from data in the coder provided; as such, it replaces any other initialization method and is sent only once per object. Any object class that should be codeable must adopt the `NSCoding` protocol and implement its methods.

It is important to consider the possible types of archiving that a coder supports. In macOS 10.2 and later, keyed archiving is preferred. You may, however, need to support classic archiving. For details, see [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i).

## Topics

### Initializing with a coder

- [`init(coder:)`](nscoding/init(coder_)~4dd5ba.md) — Initializes the receiver from data in a given unarchiver.

### Encoding with a coder

- [`encode(with:)`](nscoding/encode(with_)~108736.md) — Encodes the receiver using a given archiver.

## Relationships

### Inherited By

- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

### Conforming Types

- [`ByteCountFormatter`](bytecountformatter.md) — A formatter that converts a byte count value into a localized description that is formatted with the appropriate byte modifier (KB, MB, GB and so on).
- [`CachedURLResponse`](cachedurlresponse.md) — A cached response to a URL request.
- [`DateComponentsFormatter`](datecomponentsformatter.md) — A formatter that creates string representations of quantities of time.
- [`DateFormatter`](dateformatter.md) — A formatter that converts between dates and their textual representations.
- [`DateIntervalFormatter`](dateintervalformatter.md) — A formatter that creates string representations of time intervals.
- [`Dimension`](dimension.md) — An abstract class representing a dimensional unit of measure.
- [`EnergyFormatter`](energyformatter.md) — A formatter that provides localized descriptions of energy values.
- [`FileHandle`](filehandle.md) — An object-oriented wrapper for a file descriptor.
- [`FileWrapper`](filewrapper.md) — A representation of a node (a file, directory, or symbolic link) in the file system.
- [`Formatter`](formatter.md) — An abstract class that declares an interface for objects that create, interpret, and validate the textual representation of values.
- [`HTTPURLResponse`](httpurlresponse.md) — The metadata associated with the response to an HTTP protocol URL load request.
- [`ISO8601DateFormatter`](iso8601dateformatter.md) — A formatter that converts between dates and their ISO 8601 string representations.
- [`LengthFormatter`](lengthformatter.md) — A formatter that provides localized descriptions of linear distances, such as length and height measurements.
- [`ListFormatter`](listformatter.md) — An object that provides locale-correct formatting of a list of items using the appropriate separator and conjunction.
- [`MassFormatter`](massformatter.md) — A formatter that provides localized descriptions of mass and weight values.
- [`MeasurementFormatter`](measurementformatter.md) — A formatter that provides localized representations of units and measurements.
- [`MessagePort`](messageport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`NSAffineTransform`](nsaffinetransform.md) — A graphics coordinate transformation.
- [`NSAppleEventDescriptor`](nsappleeventdescriptor.md) — A wrapper for the Apple event descriptor data type.
- [`NSArray`](nsarray.md) — A static ordered collection of objects.
- [`NSAttributedString`](nsattributedstring.md) — A string of text that manages data, layout, and stylistic information for ranges of characters to support rendering.
- [`NSCalendar`](nscalendar.md) — A definition of the relationships between calendar units and absolute points in time, providing features for calculation and comparison of dates.
- [`NSCharacterSet`](nscharacterset.md) — An object representing a fixed set of Unicode character values for use in search operations.
- [`NSCloneCommand`](nsclonecommand.md) — A command that clones one or more scriptable objects.
- [`NSCloseCommand`](nsclosecommand.md) — A command that closes one or more scriptable objects.
- [`NSComparisonPredicate`](nscomparisonpredicate.md) — A specialized predicate for comparing expressions.
- [`NSCompoundPredicate`](nscompoundpredicate.md) — A specialized predicate that evaluates logical combinations of other predicates.
- [`NSCountCommand`](nscountcommand.md) — A command that counts the number of objects of a specified class in the specified object container.
- [`NSCountedSet`](nscountedset.md) — A mutable, unordered collection of distinct objects that may appear more than once in the collection.
- [`NSCreateCommand`](nscreatecommand.md) — A command that creates a scriptable object.
- [`NSData`](nsdata.md) — A static byte buffer in memory.
- [`NSDataDetector`](nsdatadetector.md) — A specialized regular expression object that matches natural language text for predefined data patterns.
- [`NSDate`](nsdate.md) — A representation of a specific point in time, independent of any calendar or time zone.
- [`NSDateComponents`](nsdatecomponents.md) — An object that specifies a date or time in terms of units (such as year, month, day, hour, and minute) to be evaluated in a calendar system and time zone.
- [`NSDateInterval`](nsdateinterval.md) — An object representing the span of time between a specific start date and end date.
- [`NSDecimalNumber`](nsdecimalnumber.md) — An object for representing and performing arithmetic on base-10 numbers.
- [`NSDecimalNumberHandler`](nsdecimalnumberhandler.md) — A class that adopts the decimal number behaviors protocol.
- [`NSDeleteCommand`](nsdeletecommand.md) — A command that deletes a scriptable object.
- [`NSDictionary`](nsdictionary.md) — A static collection of objects associated with unique keys.
- [`NSError`](nserror.md) — Information about an error condition including a domain, a domain-specific error code, and application-specific information.
- [`NSException`](nsexception.md) — An object that represents a special condition that interrupts the normal flow of program execution.
- [`NSExistsCommand`](nsexistscommand.md) — A command that determines whether a scriptable object exists.
- [`NSExpression`](nsexpression.md) — An expression for use in a comparison predicate.
- [`NSExtensionItem`](nsextensionitem.md) — An immutable collection of values representing different aspects of an item for an extension to act upon.
- [`NSFileSecurity`](nsfilesecurity.md) — A stub class that encapsulates security information about a file.
- [`NSGetCommand`](nsgetcommand.md) — A command that retrieves a value or object from a scriptable object.
- [`NSHashTable`](nshashtable.md) — A collection similar to a set, but with broader range of available memory semantics.
- [`NSIndexPath`](nsindexpath.md) — A list of indexes that together represent the path to a specific location in a tree of nested arrays.
- [`NSIndexSet`](nsindexset.md) — An immutable collection of unique integer values that represent indexes in another collection.
- [`NSIndexSpecifier`](nsindexspecifier.md) — A specifier representing an object in a collection (or container) with an index number.
- [`NSLocale`](nslocale.md) — Information about linguistic, cultural, and technological conventions for use in formatting data for presentation.
- [`NSLogicalTest`](nslogicaltest.md) — The logical combination of one or more specifier tests.
- [`NSMachPort`](nsmachport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`NSMapTable`](nsmaptable.md) — A collection similar to a dictionary, but with a broader range of available memory semantics.
- [`NSMeasurement`](nsmeasurement.md) — A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.
- [`NSMiddleSpecifier`](nsmiddlespecifier.md) — A specifier indicating the middle object in a collection or, if not a one-to-many relationship, the sole object.
- [`NSMoveCommand`](nsmovecommand.md) — A command that moves one or more scriptable objects.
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
- [`NSNameSpecifier`](nsnamespecifier.md) — A specifier for an object in a collection (or container) by name.
- [`NSNotification`](nsnotification.md) — A container for information broadcast through a notification center to all registered observers.
- [`NSNull`](nsnull.md) — A singleton object used to represent null values in collection objects that don’t allow `nil` values.
- [`NSNumber`](nsnumber.md) — An object wrapper for primitive scalar numeric values.
- [`NSOrderedSet`](nsorderedset.md) — A static, ordered collection of unique objects.
- [`NSOrthography`](nsorthography.md) — A description of the linguistic content of natural language text, typically used for spelling and grammar checking.
- [`NSPersonNameComponents`](nspersonnamecomponents.md) — An object that manages the separate parts of a person’s name to allow locale-aware formatting.
- [`NSPointerArray`](nspointerarray.md) — A collection similar to an array, but with a broader range of available memory semantics.
- [`NSPredicate`](nspredicate.md) — A definition of logical conditions for constraining a search for a fetch or for in-memory filtering.
- [`NSPropertySpecifier`](nspropertyspecifier.md) — A specifier for a simple attribute value, a one-to-one relationship, or all elements of a to-many relationship.
- [`NSPurgeableData`](nspurgeabledata.md) — A mutable data object containing bytes that can be discarded when they’re no longer needed.
- [`NSQuitCommand`](nsquitcommand.md) — A command that quits the specified app.
- [`NSRandomSpecifier`](nsrandomspecifier.md) — A specifier for an arbitrary object in a collection or, if not a one-to-many relationship, the sole object.
- [`NSRangeSpecifier`](nsrangespecifier.md) — A specifier for a range of objects in a container.
- [`NSRegularExpression`](nsregularexpression.md) — An immutable representation of a compiled regular expression that you apply to Unicode strings.
- [`NSRelativeSpecifier`](nsrelativespecifier.md) — A specifier that indicates an object in a collection by its position relative to another object.
- [`NSScriptCommand`](nsscriptcommand.md) — A self-contained scripting statement.
- [`NSScriptCommandDescription`](nsscriptcommanddescription.md) — A script command that a macOS app supports.
- [`NSScriptObjectSpecifier`](nsscriptobjectspecifier.md) — An abstract class used to represent natural language expressions.
- [`NSScriptWhoseTest`](nsscriptwhosetest.md) — An abstract class that provides the basis for testing specifiers one at a time or in groups.
- [`NSSet`](nsset.md) — A static, unordered collection of unique objects.
- [`NSSetCommand`](nssetcommand.md) — A command that sets one or more attributes or relationships to one or more values.
- [`NSSortDescriptor`](nssortdescriptor.md) — An immutable description of how to order a collection of objects according to a property common to all the objects.
- [`NSSpecifierTest`](nsspecifiertest.md) — A comparison between an object specifier and a test object.
- [`NSString`](nsstring.md) — A static, plain-text Unicode string object.
- [`NSTextCheckingResult`](nstextcheckingresult.md) — An occurrence of textual content found during the analysis of a block of text, such as when matching a regular expression.
- [`NSTimeZone`](nstimezone.md) — Information about standard time conventions associated with a specific geopolitical region.
- [`NSURL`](nsurl.md) — An object that represents the location of a resource, such as an item on a remote server or the path to a local file.
- [`NSURLQueryItem`](nsurlqueryitem.md) — An object representing a single name/value pair for an item in the query portion of a URL.
- [`NSURLRequest`](nsurlrequest.md) — A URL load request that is independent of protocol or URL scheme.
- [`NSUUID`](nsuuid.md) — A universally unique value that can be used to identify types, interfaces, and other items.
- [`NSUniqueIDSpecifier`](nsuniqueidspecifier.md) — A specifier for an object in a collection (or container) by unique ID.
- [`NSValue`](nsvalue.md) — A simple container for a single C or Objective-C data item.
- [`NSWhoseSpecifier`](nswhosespecifier.md) — A specifier that indicates every object in a collection matching a condition.
- [`NSXPCListenerEndpoint`](nsxpclistenerendpoint.md) — An object that names a specific XPC listener.
- [`NumberFormatter`](numberformatter.md) — A formatter that converts between numeric values and their textual representations.
- [`PersonNameComponentsFormatter`](personnamecomponentsformatter.md) — A formatter that provides localized representations of the components of a person’s name.
- [`Port`](port.md) — An abstract class that represents a communication channel.
- [`RelativeDateTimeFormatter`](relativedatetimeformatter.md) — A formatter that creates locale-aware string representations of a relative date or time.
- [`SocketPort`](socketport.md) — A port that represents a BSD socket.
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
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
