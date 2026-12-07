---
title: "identifier"
path: /documentation/backgroundtasks/bgtask/identifier
url: https://developer.apple.com/documentation/backgroundtasks/bgtask/identifier
kind: property
module: Background Tasks
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+"
---

# identifier

*Instance Property*

The string identifier of the task.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+

```swift
var identifier: String { get }
```

## Discussion

The identifier is the same as the one used to register the launch handler in [`register(forTaskWithIdentifier:using:launchHandler:)`](../bgtaskscheduler/register(fortaskwithidentifier_using_launchhandler_)~6e677a.md).
