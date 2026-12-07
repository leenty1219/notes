---
title: "BGProcessingTaskRequest"
path: /documentation/backgroundtasks/bgprocessingtaskrequest
url: https://developer.apple.com/documentation/backgroundtasks/bgprocessingtaskrequest
kind: class
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# BGProcessingTaskRequest

*Class*

A request to launch your app in the background to execute a processing task that can take minutes to complete.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
class BGProcessingTaskRequest
```

## Topics

### Initializing a Processing Task Request

- [`init(identifier:)`](bgprocessingtaskrequest/init(identifier_)~f2299b.md) — Return a new processing task request for the specified identifier.

### Setting Task Request Options

- [`requiresExternalPower`](bgprocessingtaskrequest/requiresexternalpower.md) — A Boolean specifying if the processing task requires a device connected to power.
- [`requiresNetworkConnectivity`](bgprocessingtaskrequest/requiresnetworkconnectivity.md) — A Boolean specifying if the processing task requires network connectivity.

## Relationships

### Inherits From

- [`BGTaskRequest`](bgtaskrequest.md) — An abstract class for representing task requests.

### Inherited By

- [`BGHealthResearchTaskRequest`](bghealthresearchtaskrequest.md) — A request to launch your app in the background to execute processing for a health research study in which a user participates.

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

- [`BGAppRefreshTaskRequest`](bgapprefreshtaskrequest.md) — A request to launch your app in the background to execute a short refresh task.
- [`BGTaskRequest`](bgtaskrequest.md) — An abstract class for representing task requests.
- [`BGHealthResearchTaskRequest`](bghealthresearchtaskrequest.md) — A request to launch your app in the background to execute processing for a health research study in which a user participates.
- [`BGContinuedProcessingTaskRequest`](bgcontinuedprocessingtaskrequest.md) — A request for a workload that the system continues processing even if a person backgrounds the app.
