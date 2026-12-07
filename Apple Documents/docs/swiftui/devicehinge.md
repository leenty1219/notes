---
title: "DeviceHinge"
path: /documentation/swiftui/devicehinge
url: https://developer.apple.com/documentation/swiftui/devicehinge
kind: struct
module: SwiftUI
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+"
---

# DeviceHinge

*Structure*

A type encapsulating the state of a single hinge.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+

```swift
struct DeviceHinge
```

## Overview

A hinge provides its angle along with a status determined by the system based on the current angle and device orientation. You use this type with the `View/onHingeChange(_:)` modifier.

```swift
@State private var hinge: DeviceHinge? = nil

var body: some View {
    VStack {
        if let hinge {
            AngleDisplayView(angle: hinge.angle)
            StatusDisplayView(status: hinge.status)
        } else {
            ContentUnavailableView(
                "Hinge Unavailable",
                systemImage: "rectangle.split.2x1")
        }
    }
    .onHingeChange { _, newContext in
        hinge = newContext.hinge
    }
}
```

In the example above, the current angle and status of the hinge will be displayed in the app as you interact with the hinge.

## Topics

### Getting hinge information

- [`angle`](devicehinge/angle.md) — Current angle of the hinge.
- [`status`](devicehinge/status-swift.property.md) — Current status of the hinge.
- [`DeviceHinge.Status`](devicehinge/status-swift.struct.md) — The status of an individual hinge.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Responding to hinge angle changes

- [`onHingeChange(isEnabled:_:)`](view/onhingechange(isenabled___)~09b1eb.md) — Adds an action to perform when the hinge context of the view hierarchy changes.
- [`DeviceHingeContext`](devicehingecontext.md) — A type describing the context of hinges on the device.
