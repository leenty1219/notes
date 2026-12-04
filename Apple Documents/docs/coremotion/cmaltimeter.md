---
title: "CMAltimeter"
path: /documentation/coremotion/cmaltimeter
url: https://developer.apple.com/documentation/coremotion/cmaltimeter
kind: class
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# CMAltimeter

*Class*

An object that initiates the delivery of altitude-related changes.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
class CMAltimeter
```

## Overview

Altitude events report changes in both the relative and absolute altitude. For example, a hiking app could use this object to track the user’s elevation change over the course of a hike, or to report their current absolute altitude during the hike.

Because altitude events may not be available on all devices, always call the [`isRelativeAltitudeAvailable()`](cmaltimeter/isrelativealtitudeavailable().md) method before starting relative altitude updates, and call [`isAbsoluteAltitudeAvailable()`](cmaltimeter/isabsolutealtitudeavailable().md) before starting absolute altitude updates.

After checking the availability of altitude data, call the [`startRelativeAltitudeUpdates(to:withHandler:)`](cmaltimeter/startrelativealtitudeupdates(to_withhandler_)~3b24c3.md) method to start receiving relative altitude data, or call the [`startAbsoluteAltitudeUpdates(to:withHandler:)`](cmaltimeter/startabsolutealtitudeupdates(to_withhandler_)~3d192e.md) method for absolute altitude data.

Core Motion generates events at regular intervals (regardless of whether the data has changed) and delivers them to the block you specified. When you no longer need the event data, call the [`stopRelativeAltitudeUpdates()`](cmaltimeter/stoprelativealtitudeupdates().md) or [`stopAbsoluteAltitudeUpdates()`](cmaltimeter/stopabsolutealtitudeupdates().md) methods respectively.

> **Important**
>
>  To use this API, you must include the [`NSMotionUsageDescription`](../bundleresources/information-property-list/nsmotionusagedescription.md) key in your app’s `Info.plist` file and provide a usage description string for this key. The usage description appears in the prompt that the user must accept the first time the system asks the user to access motion data for your app. If you don’t include a usage description string, your app crashes when you call this API.

## Topics

### Determining Altitude Availability

- [`isAbsoluteAltitudeAvailable()`](cmaltimeter/isabsolutealtitudeavailable().md) — Returns a Boolean value indicating whether the current device reports changes in the absolute altitude.
- [`isRelativeAltitudeAvailable()`](cmaltimeter/isrelativealtitudeavailable().md) — Returns a Boolean value indicating whether the current device supports generating data for relative altitude changes.
- [`authorizationStatus()`](cmaltimeter/authorizationstatus().md) — Returns a value indicating whether the app is authorized to retrieve altimeter data.
- [`CMAuthorizationStatus`](cmauthorizationstatus.md) — The authorization status for motion-related features.

### Starting and Stopping Altitude Updates

- [`startAbsoluteAltitudeUpdates(to:withHandler:)`](cmaltimeter/startabsolutealtitudeupdates(to_withhandler_)~3d192e.md) — Starts the delivery of absolute altitude data to the specified handler.
- [`stopAbsoluteAltitudeUpdates()`](cmaltimeter/stopabsolutealtitudeupdates().md) — Stops the delivery of absolute altitude data for this altimeter object.
- [`CMAbsoluteAltitudeHandler`](cmabsolutealtitudehandler.md) — A block for receiving absolute altitude data.
- [`startRelativeAltitudeUpdates(to:withHandler:)`](cmaltimeter/startrelativealtitudeupdates(to_withhandler_)~3b24c3.md) — Starts the delivery of relative altitude data to the specified handler.
- [`stopRelativeAltitudeUpdates()`](cmaltimeter/stoprelativealtitudeupdates().md) — Stops the delivery of relative altitude data for the altimeter object.
- [`CMAltitudeHandler`](cmaltitudehandler.md) — A block for receiving relative altitude data.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Altitude data

- [`CMAbsoluteAltitudeData`](cmabsolutealtitudedata.md) — Data that records a change in absolute altitude.
- [`CMAltitudeData`](cmaltitudedata.md) — Data for a recorded change in altitude.
