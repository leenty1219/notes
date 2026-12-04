---
title: "init(upstream:_:)"
path: /documentation/combine/publishers/maperror/init(upstream:_:)
url: https://developer.apple.com/documentation/combine/publishers/maperror/init(upstream:_:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:_:)

*Initializer*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, _ map: @escaping (Upstream.Failure) -> Failure)
```

## See Also

### Creating an error-mapping publisher

- [`init(upstream:transform:)`](init(upstream_transform_)~626bfe.md) — Creates a publisher that converts any failure from the upstream publisher into a new error.
