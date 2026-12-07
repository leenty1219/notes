---
title: "CMBodyIdentifiable"
path: /documentation/coremotion/cmbodyidentifiable
url: https://developer.apple.com/documentation/coremotion/cmbodyidentifiable
kind: protocol
module: Core Motion
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CMBodyIdentifiable

*Protocol*

A type that identifies a physical body or view for device-motion calculations.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
protocol CMBodyIdentifiable : NSObjectProtocol
```

## Overview

Adopt this protocol or use a conforming system type to associate motion sensor updates with a specific view or display. When you set [`deviceMotionBody`](cmmotionmanager/devicemotionbody.md) to an object conforming to [`CMBodyIdentifiable`](cmbodyidentifiable.md), Core Motion automatically calculates motion data, such as 3D orientation and rotation rate, relative to that view rather than the device’s physical coordinate system.

In [`UIKit`](../uikit.md), [`UIView`](../uikit/uiview.md) conforms to this protocol. Passing a view to [`deviceMotionBody`](cmmotionmanager/devicemotionbody.md) lets your app receive motion data that aligns with your user interface during orientation changes, when running in Stage Manager or Split View on iPad or iPhone Duo.

## Topics

### Motion configuration

- [`deviceMotionBody`](cmmotionmanager/devicemotionbody.md) — A physical body or view that defines the coordinate system for device-motion data.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Device motion

- [Getting processed device-motion data](getting-processed-device-motion-data.md) — Retrieve motion data that the system processed to remove environmental bias, such as the effects of gravity.
- [`CMDeviceMotion`](cmdevicemotion.md) — Encapsulated measurements of the attitude, rotation rate, and acceleration of a device.
- [`CMAttitude`](cmattitude.md) — The device’s orientation relative to a known frame of reference at a point in time.
- [`CMAttitudeReferenceFrame`](cmattitudereferenceframe.md) — Constants that indicate the frame of reference for attitude-related motion data.
- [`CMHeadphoneMotionManager`](cmheadphonemotionmanager.md) — An object that starts and manages headphone motion services.
