---
title: "init(amount:angle:eye:)"
path: /documentation/healthkit/hkvisionprism/init(amount:angle:eye:)
url: https://developer.apple.com/documentation/healthkit/hkvisionprism/init(amount:angle:eye:)
kind: init
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(amount:angle:eye:)

*Initializer*

Creates a new vision prism object, using a single quantity and an alignment angle.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(amount: HKQuantity, angle: HKQuantity, eye: HKVisionEye)
```

## Parameters

- `amount`: The strength of the correction, measured in [`prismDiopter()`](../hkunit/prismdiopter().md) units.
- `angle`: The orientation of the adjustment, measured in [`degreeAngle()`](../hkunit/degreeangle().md) units.
- `eye`: A value indicating which eye the correction applies to: [`HKVisionEye.left`](../hkvisioneye/left.md) or [`HKVisionEye.right`](../hkvisioneye/right.md).

## See Also

### Creating vision prism objects

- [`init(verticalAmount:verticalBase:horizontalAmount:horizontalBase:eye:)`](init(verticalamount_verticalbase_horizontalamount_horizontalbase_eye_)~8e2085.md) — Creates a new vision prism object that separates the correction strength into horizontal and vertical components.
