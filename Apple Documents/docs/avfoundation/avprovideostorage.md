---
title: "AVProVideoStorage"
path: /documentation/avfoundation/avprovideostorage
url: https://developer.apple.com/documentation/avfoundation/avprovideostorage
kind: class
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# AVProVideoStorage

*Class*

A class to track and manage pre-allocated storage for high data rate video capture.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
class AVProVideoStorage
```

## Overview

`AVProVideoStorage` is a singleton that manages system-wide pre-allocated storage used during high data rate video capture to ensure I/O determinism and sustain high bandwidth captures (e.g. ProRes).

## Topics

### Getting the shared storage

- [`shared`](avprovideostorage/shared.md) — Returns the singleton instance for Pro Video Storage.
- [`isSupported`](avprovideostorage/issupported.md) — Whether Pro Video Storage is supported in its current configuration.

### Inspecting capacity

- [`initialCapacity`](avprovideostorage/initialcapacity.md) — Initial size of Pro Video Storage in bytes.
- [`remainingCapacity`](avprovideostorage/remainingcapacity.md) — Current size of Pro Video Storage in bytes.
- [`replenishCapacity(completionHandler:)`](avprovideostorage/replenishcapacity(completionhandler_)~cde2b0.md) — Performs a best-effort attempt to restore Pro Video Storage to the initial capacity specified by the user in Settings app.

### Determining whether storage is busy

- [`busyReasons`](avprovideostorage/busyreasons.md) — Whether Pro Video Storage is busy and the associated reasons.
- [`AVProVideoStorage.BusyReason`](avprovideostorage/busyreason.md) — A reason that Pro Video Storage may be busy.

### Presenting the settings interface

- [`openSettings()`](avprovideostorage/opensettings().md) — Opens the Pro Video Storage UI in Settings app.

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
