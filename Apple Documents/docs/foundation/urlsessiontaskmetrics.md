---
title: "URLSessionTaskMetrics"
path: /documentation/foundation/urlsessiontaskmetrics
url: https://developer.apple.com/documentation/foundation/urlsessiontaskmetrics
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# URLSessionTaskMetrics

*Class*

An object encapsulating the metrics for a session task.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class URLSessionTaskMetrics
```

## Overview

Each [`URLSessionTaskMetrics`](urlsessiontaskmetrics.md) object contains the [`taskInterval`](urlsessiontaskmetrics/taskinterval.md) and [`redirectCount`](urlsessiontaskmetrics/redirectcount.md), as well as metrics for each request-and-response transaction made during the execution of the task.

## Topics

### Creating task metrics

- [`init()`](urlsessiontaskmetrics/init().md) — Creates a task metrics instance. *(deprecated)*

### Accessing task metrics

- [`transactionMetrics`](urlsessiontaskmetrics/transactionmetrics.md) — An array of metrics for each individual request-response transaction made during the execution of the task.
- [`URLSessionTaskTransactionMetrics`](urlsessiontasktransactionmetrics.md) — An object that encapsualtes the performance metrics collected by the URL Loading System during the execution of a session task.
- [`taskInterval`](urlsessiontaskmetrics/taskinterval.md) — The time interval between when a task is instantiated and when the task is completed.
- [`redirectCount`](urlsessiontaskmetrics/redirectcount.md) — The number of redirects that occurred during the execution of the task.

### Type Methods

- [`new()`](urlsessiontaskmetrics/new().md) — Creates a task metrics instance. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Collecting task metrics

- [`urlSession(_:task:didFinishCollecting:)`](urlsessiontaskdelegate/urlsession(__task_didfinishcollecting_)~c5eb1f.md) — Tells the delegate that the session finished collecting metrics for the task.
