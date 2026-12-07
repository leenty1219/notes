---
title: "init(error:)"
path: /documentation/combine/fail/init(error:)
url: https://developer.apple.com/documentation/combine/fail/init(error:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(error:)

*Initializer*

Creates a publisher that immediately terminates with the specified failure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(error: Failure)
```

## Parameters

- `error`: The failure to send when terminating the publisher.

## See Also

### Creating a fail publisher

- [`init(outputType:failure:)`](init(outputtype_failure_)~762fdb.md) — Creates publisher with the given output type, that immediately terminates with the specified failure.
