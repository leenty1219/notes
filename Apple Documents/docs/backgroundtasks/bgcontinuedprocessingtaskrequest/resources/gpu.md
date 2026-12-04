---
title: "gpu"
path: /documentation/backgroundtasks/bgcontinuedprocessingtaskrequest/resources/gpu
url: https://developer.apple.com/documentation/backgroundtasks/bgcontinuedprocessingtaskrequest/resources/gpu
kind: property
module: Background Tasks
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# gpu

*Type Property*

An option that indicates a long-running task requires the GPU.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
static var gpu: BGContinuedProcessingTaskRequest.Resources { get }
```

## Mentioned in

- [Performing long-running tasks on iOS and iPadOS](../../performing-long-running-tasks-on-ios-and-ipados.md)

## Discussion

The system requires your app to have the [`Background GPU Access`](../../../bundleresources/entitlements/com.apple.developer.background-tasks.continued-processing.gpu.md) entitlement with a value of `true` to use the GPU in the background. To do that, enable the Background GPU Access capability on your app’s target. For more information about capabilities in Xcode, see [Adding capabilities to your app](../../../xcode/adding-capabilities-to-your-app.md).

Not all devices support background GPU use. For more information, see [Performing long-running tasks on iOS and iPadOS](../../performing-long-running-tasks-on-ios-and-ipados.md).
