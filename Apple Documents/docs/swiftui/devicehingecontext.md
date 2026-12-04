---
title: "DeviceHingeContext"
path: /documentation/swiftui/devicehingecontext
url: https://developer.apple.com/documentation/swiftui/devicehingecontext
kind: struct
module: SwiftUI
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+"
---

# DeviceHingeContext

*Structure*

A type describing the context of hinges on the device.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+

```swift
struct DeviceHingeContext
```

## Overview

You use this type with the `View/onHingeChange(_:)` view modifier.

## Topics

### Getting hinge context information

- [`hinge`](devicehingecontext/hinge.md) — The current hinge of the device.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Responding to hinge angle changes

- [`onHingeChange(isEnabled:_:)`](view/onhingechange(isenabled___)~09b1eb.md) — Adds an action to perform when the hinge context of the view hierarchy changes.
- [`DeviceHinge`](devicehinge.md) — A type encapsulating the state of a single hinge.
