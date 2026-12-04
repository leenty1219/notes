---
title: "BGAppRefreshTask"
path: /documentation/backgroundtasks/bgapprefreshtask
url: https://developer.apple.com/documentation/backgroundtasks/bgapprefreshtask
kind: class
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# BGAppRefreshTask

*Class*

An object representing a short task typically used to refresh content that’s run while the app is in the background.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
class BGAppRefreshTask
```

## Mentioned in

- [Choosing Background Strategies for Your App](choosing-background-strategies-for-your-app.md)

## Overview

Use app refresh tasks for updating your app with small bits of information, such as the latest stock values.

Executing app refresh tasks requires setting the `fetch` [`UIBackgroundModes`](../bundleresources/information-property-list/uibackgroundmodes.md) capability. For information on setting this capability, see [`BGTaskScheduler`](bgtaskscheduler.md).

## Relationships

### Inherits From

- [`BGTask`](bgtask.md) — An abstract class for the framework’s tasks.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Background tasks

- [Using background tasks to update your app](../uikit/using-background-tasks-to-update-your-app.md) — Configure your app to perform tasks in the background to make efficient use of processing time and power.
- [Refreshing and Maintaining Your App Using Background Tasks](refreshing-and-maintaining-your-app-using-background-tasks.md) — Use scheduled background tasks for refreshing your app content and for performing maintenance.
- [Choosing Background Strategies for Your App](choosing-background-strategies-for-your-app.md) — Select the best method of scheduling background runtime for your app.
- [`BGProcessingTask`](bgprocessingtask.md) — A time-consuming processing task that runs while the app is in the background.
- [`BGHealthResearchTask`](bghealthresearchtask.md) — A time-consuming, necessary processing task that runs while the app is in the background to prepare data essential to a health research study.
