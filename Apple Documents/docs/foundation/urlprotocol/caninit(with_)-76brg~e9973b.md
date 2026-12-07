---
title: "canInit(with:)"
path: /documentation/foundation/urlprotocol/caninit(with:)-76brg
url: https://developer.apple.com/documentation/foundation/urlprotocol/caninit(with:)-76brg
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# canInit(with:)

*Type Method*

Determines whether the protocol subclass can handle the specified request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func canInit(with request: URLRequest) -> Bool
```

## Parameters

- `request`: The request to be handled.

## Return Value

[`true`](../../swift/true.md) if the protocol subclass can handle `request`, otherwise [`false`](../../swift/false.md).

## Discussion

A subclass should inspect `request` and determine whether or not the implementation can perform a load with that request.

This is an abstract method and subclasses must provide an implementation.

## See Also

### Determining If a subclass can handle a request

- [`canInit(with:)`](caninit(with_)-18gbo~f5e52f.md) — Determines whether the protocol subclass can handle the specified task.
