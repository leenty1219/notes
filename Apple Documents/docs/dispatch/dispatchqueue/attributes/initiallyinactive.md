---
title: "initiallyInactive"
path: /documentation/dispatch/dispatchqueue/attributes/initiallyinactive
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/attributes/initiallyinactive
kind: property
module: Dispatch
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+"
---

# initiallyInactive

*Type Property*

The newly created queue is inactive.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+

```swift
static let initiallyInactive: DispatchQueue.Attributes
```

## Discussion

Normally, a newly created queue schedules submitted blocks for execution immediately. Use this attribute to prevent the queue from scheduling blocks until you call its [`activate()`](../../dispatchobject/activate().md) method.

## See Also

### Attributes

- [`concurrent`](concurrent.md) — The queue schedules tasks concurrently.
