---
title: "ProgressReporting"
path: /documentation/foundation/progressreporting
url: https://developer.apple.com/documentation/foundation/progressreporting
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ProgressReporting

*Protocol*

An interface for objects that report progress using a single progress instance.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol ProgressReporting : NSObjectProtocol
```

## Overview

Create the returned progress object using [`ProgressReporting`](progressreporting.md). The resulting object has no parent allowing the caller to add it to a progress tree using [`ProgressReporting`](progressreporting.md).

You can return a single progress object or a progress tree. If you are creating a progress tree, add the children to the returned progress object as described in [Reporting Progress for Multiple Operations](progress.md#Reporting-Progress-for-Multiple-Operations).

You are responsible for setting and updating the [`ProgressReporting`](progressreporting.md) of any [`Progress`](progress.md) object you create.

## Topics

### Custom Class Progress

- [`progress`](progressreporting/progress.md) — The progress object returned by the class.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`NSBundleResourceRequest`](nsbundleresourcerequest.md) — A resource manager you use to download content hosted on the App Store at the time your app needs it. *(deprecated)*
- [`OperationQueue`](operationqueue.md) — A queue that regulates the execution of operations.
- [`URLSessionDataTask`](urlsessiondatatask.md) — A URL session task that returns downloaded data directly to the app in memory.
- [`URLSessionDownloadTask`](urlsessiondownloadtask.md) — A URL session task that stores downloaded data to a file.
- [`URLSessionStreamTask`](urlsessionstreamtask.md) — A URL session task that is stream-based.
- [`URLSessionTask`](urlsessiontask.md) — A task, like downloading a specific resource, performed in a URL session.
- [`URLSessionUploadTask`](urlsessionuploadtask.md) — A URL session task that uploads data to the network in a request body.
- [`URLSessionWebSocketTask`](urlsessionwebsockettask.md) — A URL session task that communicates over the WebSockets protocol standard.

## See Also

### Progress

- [`Progress`](progress.md) — An object that conveys ongoing progress to the user for a specified task.
