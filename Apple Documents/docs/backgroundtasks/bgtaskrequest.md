---
title: "BGTaskRequest"
path: /documentation/backgroundtasks/bgtaskrequest
url: https://developer.apple.com/documentation/backgroundtasks/bgtaskrequest
kind: class
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# BGTaskRequest

*Class*

An abstract class for representing task requests.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
class BGTaskRequest
```

## Topics

### Configuring a Task Request

- [`earliestBeginDate`](bgtaskrequest/earliestbegindate.md) — The earliest date and time at which to run the task.
- [`identifier`](bgtaskrequest/identifier.md) — The identifier of the task associated with the request.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`BGAppRefreshTaskRequest`](bgapprefreshtaskrequest.md) — A request to launch your app in the background to execute a short refresh task.
- [`BGContinuedProcessingTaskRequest`](bgcontinuedprocessingtaskrequest.md) — A request for a workload that the system continues processing even if a person backgrounds the app.
- [`BGProcessingTaskRequest`](bgprocessingtaskrequest.md) — A request to launch your app in the background to execute a processing task that can take minutes to complete.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Task requests

- [`BGProcessingTaskRequest`](bgprocessingtaskrequest.md) — A request to launch your app in the background to execute a processing task that can take minutes to complete.
- [`BGAppRefreshTaskRequest`](bgapprefreshtaskrequest.md) — A request to launch your app in the background to execute a short refresh task.
- [`BGHealthResearchTaskRequest`](bghealthresearchtaskrequest.md) — A request to launch your app in the background to execute processing for a health research study in which a user participates.
- [`BGContinuedProcessingTaskRequest`](bgcontinuedprocessingtaskrequest.md) — A request for a workload that the system continues processing even if a person backgrounds the app.
