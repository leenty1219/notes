---
title: "init(outputType:failure:)"
path: /documentation/combine/fail/init(outputtype:failure:)
url: https://developer.apple.com/documentation/combine/fail/init(outputtype:failure:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(outputType:failure:)

*Initializer*

Creates publisher with the given output type, that immediately terminates with the specified failure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(outputType: Output.Type, failure: Failure)
```

## Parameters

- `outputType`: The output type exposed by this publisher.
- `failure`: The failure to send when terminating the publisher.

## Discussion

Use this initializer to create a `Fail` publisher that can work with subscribers or publishers that expect a given output type.

## See Also

### Creating a fail publisher

- [`init(error:)`](init(error_)~7dafa1.md) — Creates a publisher that immediately terminates with the specified failure.
