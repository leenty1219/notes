---
title: "CMMagnetometerHandler"
path: /documentation/coremotion/cmmagnetometerhandler
url: https://developer.apple.com/documentation/coremotion/cmmagnetometerhandler
kind: typealias
module: Core Motion
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# CMMagnetometerHandler

*Type Alias*

The type of block callback for handling magnetometer data.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
typealias CMMagnetometerHandler = (CMMagnetometerData?, (any Error)?) -> Void
```

## Discussion

Blocks of type `CMMagnetometerHandler` are called when there is magnetometer data to process. You pass the block into the [`startMagnetometerUpdates(to:withHandler:)`](cmmotionmanager/startmagnetometerupdates(to_withhandler_)~7b423c.md) method as the second argument. Blocks of this type return no value but take two arguments:

- **`magnetometerData`**: An object that encapsulates a [`CMMagneticField`](cmmagneticfield.md) structure with fields holding magnetic-field values for the three axes of movement.
- **`error`**: An error object representing an error encountered in providing magnetometer data. If an error occurs, you should stop magnetometer updates and inform the user of the problem. If there is no error, this argument is `nil`. Core Motion errors are of the [`CMErrorDomain`](cmerrordomain.md) domain and the [`CMError`](cmerror.md) type.

## See Also

### Managing Magnetometer Updates

- [`magnetometerUpdateInterval`](cmmotionmanager/magnetometerupdateinterval.md) — The interval, in seconds, at which the system delivers magnetometer data to the block handler.
- [`startMagnetometerUpdates(to:withHandler:)`](cmmotionmanager/startmagnetometerupdates(to_withhandler_)~7b423c.md) — Starts magnetometer updates on an operation queue and with a specified handler.
- [`startMagnetometerUpdates()`](cmmotionmanager/startmagnetometerupdates().md) — Starts magnetometer updates without a block handler.
- [`stopMagnetometerUpdates()`](cmmotionmanager/stopmagnetometerupdates().md) — Stops magnetometer updates.
- [`magnetometerData`](cmmotionmanager/magnetometerdata.md) — The latest sample of magnetometer data.
