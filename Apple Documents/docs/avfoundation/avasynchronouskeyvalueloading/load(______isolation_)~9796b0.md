---
title: "load(_:_:_:isolation:)"
path: /documentation/avfoundation/avasynchronouskeyvalueloading/load(_:_:_:isolation:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronouskeyvalueloading/load(_:_:_:isolation:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# load(_:_:_:isolation:)

*Instance Method*

Loads two or more properties asynchronously and returns the values.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@backDeployed(before: macOS 26.0, iOS 26.0, tvOS 26.0, watchOS 26.0, visionOS 26.0)
func load<A, B, each C>(_ firstProperty: AVAsyncProperty<Self, A>, _ secondProperty: AVAsyncProperty<Self, B>, _ properties: repeat AVAsyncProperty<Self, each C>, isolation: isolated (any Actor)? = #isolation) async throws -> (A, B, repeat each C)
```

## Parameters

- `firstProperty`: A property to load.
- `secondProperty`: A second property to load.
- `properties`: Additional properties to load.
- `isolation`: The isolation context.

## Return Value

The loaded properties in a tuple.

## Discussion

See the [`load(_:isolation:)`](load(__isolation_)~97ee9f.md) method for more information.

## See Also

### Loading property values

- [`load(_:isolation:)`](load(__isolation_)~97ee9f.md) — Loads a property asynchronously and returns the value.
