---
title: "NSCopying"
path: /documentation/foundation/nscopying
url: https://developer.apple.com/documentation/foundation/nscopying
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCopying

*Protocol*

A protocol that objects adopt to provide functional copies of themselves.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSCopying
```

## Overview

The exact meaning of “copy” can vary from class to class, but a copy must be a functionally independent object with values identical to the original at the time the copy was made. A copy produced with [`NSCopying`](nscopying.md) is implicitly retained by the sender, who is responsible for releasing it.

[`NSCopying`](nscopying.md) declares one method, [`copy(with:)`](nscopying/copy(with_)~ded7d4.md), but copying is commonly invoked with the convenience method [`copy()`](../objectivec/nsobject-swift.class/copy().md). The [`copy()`](../objectivec/nsobject-swift.class/copy().md) method is defined for all objects inheriting from [`NSObject`](../objectivec/nsobject-swift.class.md) and simply invokes [`copy(with:)`](nscopying/copy(with_)~ded7d4.md) with the default zone.

Your options for implementing this protocol are as follows:

- Implement [`NSCopying`](nscopying.md) using [`alloc`](../objectivec/nsobject-swift.class/alloc.md) and `init...` in classes that don’t inherit [`copy(with:)`](nscopying/copy(with_)~ded7d4.md).
- Implement [`NSCopying`](nscopying.md) by invoking the superclass’s [`copy(with:)`](nscopying/copy(with_)~ded7d4.md) when `NSCopying` behavior is inherited. If the superclass implementation might use the [`NSCopyObject`](nscopyobject.md) function, make explicit assignments to pointer instance variables for retained objects.
- Implement [`NSCopying`](nscopying.md) by retaining the original instead of creating a new copy when the class and its contents are immutable.

If a subclass inherits [`NSCopying`](nscopying.md) from its superclass and declares additional instance variables, the subclass has to override [`copy(with:)`](nscopying/copy(with_)~ded7d4.md) to properly handle its own instance variables, invoking the superclass’s implementation first.

## Topics

### Copying

- [`copy(with:)`](nscopying/copy(with_)~ded7d4.md) — Returns a new instance that’s a copy of the receiver.

## Relationships

### Conforming Types

- [`ByteCountFormatter`](bytecountformatter.md) — A formatter that converts a byte count value into a localized description that is formatted with the appropriate byte modifier (KB, MB, GB and so on).
- [`CachedURLResponse`](cachedurlresponse.md) — A cached response to a URL request.
- [`DateComponentsFormatter`](datecomponentsformatter.md) — A formatter that creates string representations of quantities of time.
- [`DateFormatter`](dateformatter.md) — A formatter that converts between dates and their textual representations.
- [`DateIntervalFormatter`](dateintervalformatter.md) — A formatter that creates string representations of time intervals.
- [`Dimension`](dimension.md) — An abstract class representing a dimensional unit of measure.
- [`EnergyFormatter`](energyformatter.md) — A formatter that provides localized descriptions of energy values.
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
- [`NSAppleScript`](nsapplescript.md) — An object that provides the ability to load, compile, and execute scripts.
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
- [`NSItemProvider`](nsitemprovider.md) — An item provider for conveying data or a file between processes during drag-and-drop or copy-and-paste activities, or from a host app to an app extension.
- [`NSLocale`](nslocale.md) — Information about linguistic, cultural, and technological conventions for use in formatting data for presentation.
- [`NSMachPort`](nsmachport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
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
- [`NSNotification`](nsnotification.md) — A container for information broadcast through a notification center to all registered observers.
- [`NSNull`](nsnull.md) — A singleton object used to represent null values in collection objects that don’t allow `nil` values.
- [`NSNumber`](nsnumber.md) — An object wrapper for primitive scalar numeric values.
- [`NSOrderedSet`](nsorderedset.md) — A static, ordered collection of unique objects.
- [`NSOrthography`](nsorthography.md) — A description of the linguistic content of natural language text, typically used for spelling and grammar checking.
- [`NSPersonNameComponents`](nspersonnamecomponents.md) — An object that manages the separate parts of a person’s name to allow locale-aware formatting.
- [`NSPointerArray`](nspointerarray.md) — A collection similar to an array, but with a broader range of available memory semantics.
- [`NSPointerFunctions`](nspointerfunctions.md) — An instance of `NSPointerFunctions` defines callout functions appropriate for managing a pointer reference held somewhere else.
- [`NSPredicate`](nspredicate.md) — A definition of logical conditions for constraining a search for a fetch or for in-memory filtering.
- [`NSPurgeableData`](nspurgeabledata.md) — A mutable data object containing bytes that can be discarded when they’re no longer needed.
- [`NSRegularExpression`](nsregularexpression.md) — An immutable representation of a compiled regular expression that you apply to Unicode strings.
- [`NSSet`](nsset.md) — A static, unordered collection of unique objects.
- [`NSSortDescriptor`](nssortdescriptor.md) — An immutable description of how to order a collection of objects according to a property common to all the objects.
- [`NSString`](nsstring.md) — A static, plain-text Unicode string object.
- [`NSTextCheckingResult`](nstextcheckingresult.md) — An occurrence of textual content found during the analysis of a block of text, such as when matching a regular expression.
- [`NSTimeZone`](nstimezone.md) — Information about standard time conventions associated with a specific geopolitical region.
- [`NSURL`](nsurl.md) — An object that represents the location of a resource, such as an item on a remote server or the path to a local file.
- [`NSURLComponents`](nsurlcomponents.md) — An object that parses URLs into and constructs URLs from their constituent parts.
- [`NSURLQueryItem`](nsurlqueryitem.md) — An object representing a single name/value pair for an item in the query portion of a URL.
- [`NSURLRequest`](nsurlrequest.md) — A URL load request that is independent of protocol or URL scheme.
- [`NSUUID`](nsuuid.md) — A universally unique value that can be used to identify types, interfaces, and other items.
- [`NSUserNotification`](nsusernotification.md) — A notification that can be scheduled for display in the notification center. *(deprecated)*
- [`NSUserNotificationAction`](nsusernotificationaction.md) — An action that the user can take in response to receiving a notification. *(deprecated)*
- [`NSValue`](nsvalue.md) — A simple container for a single C or Objective-C data item.
- [`NumberFormatter`](numberformatter.md) — A formatter that converts between numeric values and their textual representations.
- [`PersonNameComponentsFormatter`](personnamecomponentsformatter.md) — A formatter that provides localized representations of the components of a person’s name.
- [`Port`](port.md) — An abstract class that represents a communication channel.
- [`RelativeDateTimeFormatter`](relativedatetimeformatter.md) — A formatter that creates locale-aware string representations of a relative date or time.
- [`Scanner`](scanner.md) — A string parser that scans for substrings or characters in a character set, and for numeric values from decimal, hexadecimal, and floating-point representations.
- [`SocketPort`](socketport.md) — A port that represents a BSD socket.
- [`URLCredential`](urlcredential.md) — `A`n authentication credential consisting of information specific to the type of credential and the type of persistent storage to use, if any.
- [`URLProtectionSpace`](urlprotectionspace.md) — A server or an area on a server, commonly referred to as a realm, that requires authentication.
- [`URLResponse`](urlresponse.md) — The metadata associated with the response to a URL load request, independent of protocol and URL scheme.
- [`URLSessionConfiguration`](urlsessionconfiguration.md) — A configuration object that defines behavior and policies for a URL session.
- [`URLSessionDataTask`](urlsessiondatatask.md) — A URL session task that returns downloaded data directly to the app in memory.
- [`URLSessionDownloadTask`](urlsessiondownloadtask.md) — A URL session task that stores downloaded data to a file.
- [`URLSessionStreamTask`](urlsessionstreamtask.md) — A URL session task that is stream-based.
- [`URLSessionTask`](urlsessiontask.md) — A task, like downloading a specific resource, performed in a URL session.
- [`URLSessionUploadTask`](urlsessionuploadtask.md) — A URL session task that uploads data to the network in a request body.
- [`URLSessionWebSocketTask`](urlsessionwebsockettask.md) — A URL session task that communicates over the WebSockets protocol standard.
- [`Unit`](unit.md) — An abstract class representing a unit of measure.
- [`UnitAcceleration`](unitacceleration.md) — A unit of measure for acceleration.
- [`UnitAngle`](unitangle.md) — A unit of measure for planar angle and rotation.
- [`UnitArea`](unitarea.md) — A unit of measure for area.
- [`UnitConcentrationMass`](unitconcentrationmass.md) — A unit of measure for concentration of mass.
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
- [`XMLDTD`](xmldtd.md) — A representation of a Document Type Definition.
- [`XMLDTDNode`](xmldtdnode.md) — A representation of element, attribute-list, entity, and notation declarations in a Document Type Definition.
- [`XMLDocument`](xmldocument.md) — An XML document as internalized into a logical tree structure.
- [`XMLElement`](xmlelement.md) — The element nodes in an XML tree structure.
- [`XMLNode`](xmlnode.md) — The nodes in the abstract, logical tree structure that represents an XML document.

## See Also

### Copying

- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
