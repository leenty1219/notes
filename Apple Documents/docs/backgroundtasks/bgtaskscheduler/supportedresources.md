---
title: "supportedResources"
path: /documentation/backgroundtasks/bgtaskscheduler/supportedresources
url: https://developer.apple.com/documentation/backgroundtasks/bgtaskscheduler/supportedresources
kind: property
module: Background Tasks
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# supportedResources

*Type Property*

Additional system resources that a continuous background task can request.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class var supportedResources: BGContinuedProcessingTaskRequest.Resources { get }
```

## Mentioned in

- [Performing long-running tasks on iOS and iPadOS](../performing-long-running-tasks-on-ios-and-ipados.md)

## Discussion

The [`BGContinuedProcessingTaskRequest.Resources`](../bgcontinuedprocessingtaskrequest/resources.md) enumeration indicates optional system resources that a specific [`BGContinuedProcessingTaskRequest`](../bgcontinuedprocessingtaskrequest.md) instance can request through its [`requiredResources`](../bgcontinuedprocessingtaskrequest/requiredresources.md) property.

Before requesting a resource, check this property to ensure that the device supports it.
