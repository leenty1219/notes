---
title: "init(rawValue:)"
path: /documentation/authenticationservices/asauthorization/openidoperation/init(rawvalue:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorization/openidoperation/init(rawvalue:)
kind: init
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(rawValue:)

*Initializer*

Creates an operation from the given string.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(rawValue: String)
```

## Parameters

- `rawValue`: The name of the operation.

## Discussion

Typically you use one of the predefined operations, like [`operationLogin`](operationlogin.md), instead of initializing one from a string.

## See Also

### Creating an Operation

- [`init(_:)`](init(__)~00a2b9.md) — Creates an operation from the given string.
