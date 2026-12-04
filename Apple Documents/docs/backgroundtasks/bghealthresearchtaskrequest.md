---
title: "BGHealthResearchTaskRequest"
path: /documentation/backgroundtasks/bghealthresearchtaskrequest
url: https://developer.apple.com/documentation/backgroundtasks/bghealthresearchtaskrequest
kind: class
module: Background Tasks
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+"
---

# BGHealthResearchTaskRequest

*Class*

A request to launch your app in the background to execute processing for a health research study in which a user participates.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+

```swift
class BGHealthResearchTaskRequest
```

## Mentioned in

- [Choosing Background Strategies for Your App](choosing-background-strategies-for-your-app.md)

## Topics

### Setting file permissions

- [`protectionTypeOfRequiredData`](bghealthresearchtaskrequest/protectiontypeofrequireddata.md) — The file protection required to access health research data relevant to complete the task.

## Relationships

### Inherits From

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
- [`BGTaskRequest`](bgtaskrequest.md) — An abstract class for representing task requests.
- [`BGContinuedProcessingTaskRequest`](bgcontinuedprocessingtaskrequest.md) — A request for a workload that the system continues processing even if a person backgrounds the app.
