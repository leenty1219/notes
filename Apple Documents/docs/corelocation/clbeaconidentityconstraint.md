---
title: "CLBeaconIdentityConstraint"
path: /documentation/corelocation/clbeaconidentityconstraint
url: https://developer.apple.com/documentation/corelocation/clbeaconidentityconstraint
kind: class
module: Core Location
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)"
---

# CLBeaconIdentityConstraint

*Class*

Identity characteristics that can match one or more beacons.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)

```swift
class CLBeaconIdentityConstraint
```

## Overview

A constraint specifies beacon identity characteristics. Use constraints to check for matching beacons by comparing the beacon’s identity characteristics ([`uuid`](clbeacon/uuid.md), [`major`](clbeacon/major.md), and [`minor`](clbeacon/minor.md)) to those in the constraint.

Constraints always specify a UUID value, but the major and minor values are optional. A beacon satisfies the constraint if all three identity characteristics of the beacon match the same characteristic of the constraint. Major and minor characteristics are wildcards if they have no value. A major or minor wildcard value matches any value in the beacon’s corresponding characteristic.

## Topics

### Getting the beacon identity

- [`major`](clbeaconidentityconstraint/major.md) — The constraint’s value for the major identity characteristic.
- [`minor`](clbeaconidentityconstraint/minor.md) — The constraint’s value for the minor identity characteristic.

## Relationships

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Classes

- [`CLBeaconRegion`](clbeaconregion.md) — A region for detecting the presence of iBeacon devices. *(deprecated)*
- [`CLCircularRegion`](clcircularregion.md) — A circular geographic region that a center point and radius deine. *(deprecated)*
