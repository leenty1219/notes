---
title: "DispatchQoS.QoSClass"
path: /documentation/dispatch/dispatchqos/qosclass-swift.enum
url: https://developer.apple.com/documentation/dispatch/dispatchqos/qosclass-swift.enum
kind: enum
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchQoS.QoSClass

*Enumeration*

Quality-of-service classes that specify the priorities for executing tasks.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum QoSClass
```

## Overview

Use quality-of-service classes to communicate the intent behind the work that your app performs. The system uses those intentions to determine the best way to execute your tasks given the available resources. For example, the system gives higher priority to threads that contain user-interactive tasks to ensure that those tasks are executed quickly. Conversely, it gives lower priority to background tasks, and may attempt to save power by executing them on more power-efficient CPU cores. The system determines how to execute your tasks dynamically based on system conditions and the tasks you schedule.

## Topics

### Getting the Quality-of-Service Class

- [`DispatchQoS.QoSClass.userInteractive`](qosclass-swift.enum/userinteractive.md) — The quality-of-service class for user-interactive tasks, such as animations, event handling, or updating your app’s user interface.
- [`DispatchQoS.QoSClass.userInitiated`](qosclass-swift.enum/userinitiated.md) — The quality-of-service class for tasks that prevent the user from actively using your app.
- [`DispatchQoS.QoSClass.default`](qosclass-swift.enum/default.md) — The default quality-of-service class.
- [`DispatchQoS.QoSClass.utility`](qosclass-swift.enum/utility.md) — The quality-of-service class for tasks that the user does not track actively.
- [`DispatchQoS.QoSClass.background`](qosclass-swift.enum/background.md) — The quality-of-service class for maintenance or cleanup tasks that you create.
- [`DispatchQoS.QoSClass.unspecified`](qosclass-swift.enum/unspecified.md) — The absence of a quality-of-service class.

### Initializing the Type

- [`init(rawValue:)`](qosclass-swift.enum/init(rawvalue_)~856649.md) — Initializes the type with a raw value.
- [`rawValue`](qosclass-swift.enum/rawvalue.md) — The value of the raw type.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a QoS Structure

- [`init(qosClass:relativePriority:)`](init(qosclass_relativepriority_)~cd6c5c.md) — Creates a new `DispatchQoS` object with the specified QoS class and relative priority.
