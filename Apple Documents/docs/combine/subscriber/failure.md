---
title: "Failure"
path: /documentation/combine/subscriber/failure
url: https://developer.apple.com/documentation/combine/subscriber/failure
kind: associatedtype
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Failure

*Associated Type*

The kind of errors this subscriber might receive.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
associatedtype Failure : Error
```

## Discussion

Use `Never` if this `Subscriber` cannot receive errors.

## See Also

### Declaring supporting types

- [`Input`](input.md) — The kind of values this subscriber receives.
