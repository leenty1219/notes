---
title: "CMMotionActivity"
path: /documentation/coremotion/cmmotionactivity
url: https://developer.apple.com/documentation/coremotion/cmmotionactivity
kind: class
module: Core Motion
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 15.0+, watchOS 2.0+"
---

# CMMotionActivity

*Class*

The data for a single motion update event.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 15.0+, watchOS 2.0+

```swift
class CMMotionActivity
```

## Overview

On devices that support motion, you can use a [`CMMotionActivityManager`](cmmotionactivitymanager.md) or [`CMHeadphoneActivityManager`](cmheadphoneactivitymanager.md) object to request updates when the current type of motion changes. When a change occurs, the update information is packaged into a [`CMMotionActivity`](cmmotionactivity.md) object and sent to your app.

The motion-related properties of this class aren’t mutually exclusive. In other words, it’s possible for more than one of the motion-related properties to contain the value [`true`](../swift/true.md). For example, if the user was driving in a car and the car stopped at a red light, the update event associated with that change in motion would have both the [`automotive`](cmmotionactivity/automotive.md) and [`stationary`](cmmotionactivity/stationary.md) properties set to [`true`](../swift/true.md). It’s also possible for all of the properties to be set to [`false`](../swift/false.md) when the device is in motion but the movement doesn’t correlate to walking, running, cycling, or automotive travel.

You don’t create instances of this class yourself. The [`CMMotionActivityManager`](cmmotionactivitymanager.md) object creates them and sends them to the handler block you registered. For more information about how to initiate the delivery of motion activity updates to your app, see [`CMMotionActivityManager`](cmmotionactivitymanager.md).

## Topics

### Getting the Type of Motion

- [`stationary`](cmmotionactivity/stationary.md) — A Boolean indicating whether the device is stationary.
- [`walking`](cmmotionactivity/walking.md) — A Boolean indicating whether the device is on a walking person.
- [`running`](cmmotionactivity/running.md) — A Boolean indicating whether the device is on a running person.
- [`automotive`](cmmotionactivity/automotive.md) — A Boolean indicating whether the device is in an automobile.
- [`cycling`](cmmotionactivity/cycling.md) — A Boolean indicating whether the device is in a bicycle.
- [`unknown`](cmmotionactivity/unknown.md) — A Boolean indicating whether the type of motion is unknown.

### Getting Metadata for the Motion

- [`startDate`](cmmotionactivity/startdate.md) — The time at which the change in motion occurred.
- [`confidence`](cmmotionactivity/confidence.md) — The confidence in the assessment of the motion type.
- [`CMMotionActivityConfidence`](cmmotionactivityconfidence.md) — The confidence that the motion data is accurate.

## Relationships

### Inherits From

- [`CMLogItem`](cmlogitem.md) — The base class for all motion-related data objects.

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

### Activity

- [`CMMotionActivityManager`](cmmotionactivitymanager.md) — An object that manages access to the motion data stored by the device.
- [`CMHeadphoneActivityManager`](cmheadphoneactivitymanager.md) — An object that starts and manages headphone activity services.
- [Getting motion-activity data from headphones](getting-motion-activity-data-from-headphones.md) — Configure your app to listen for motion-activity changes from headphones.
