---
title: "CMAcceleration"
path: /documentation/coremotion/cmacceleration
url: https://developer.apple.com/documentation/coremotion/cmacceleration
kind: struct
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMAcceleration

*Structure*

The type of a structure containing 3-axis acceleration values.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
struct CMAcceleration
```

## Overview

A G is a unit of gravitation force equal to that exerted by the earth’s gravitational field (9.81 m s−2).

## Topics

### Initializers

- [`init()`](cmacceleration/init().md)
- [`init(x:y:z:)`](cmacceleration/init(x_y_z_)~aa86f1.md)

### Getting the Acceleration Values

- [`x`](cmacceleration/x.md) — X-axis acceleration in G’s (gravitational force).
- [`y`](cmacceleration/y.md) — Y-axis acceleration in G’s (gravitational force).
- [`z`](cmacceleration/z.md) — Z-axis acceleration in G’s (gravitational force).

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Accessing Accelerometer Data

- [`acceleration`](cmaccelerometerdata/acceleration.md) — The acceleration measured by the accelerometer.
