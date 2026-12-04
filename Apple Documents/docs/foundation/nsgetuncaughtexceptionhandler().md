---
title: "NSGetUncaughtExceptionHandler()"
path: /documentation/foundation/nsgetuncaughtexceptionhandler()
url: https://developer.apple.com/documentation/foundation/nsgetuncaughtexceptionhandler()
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSGetUncaughtExceptionHandler()

*Function*

Returns the top-level error handler.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSGetUncaughtExceptionHandler() -> ((NSException) -> Void)?
```

## Return Value

A pointer to the top-level error-handling function where you can perform last-minute logging before the program terminates.

## See Also

### Related Documentation

- [`NSSetUncaughtExceptionHandler(_:)`](nssetuncaughtexceptionhandler(__)~752eb0.md) — Changes the top-level error handler.

### Functions

- [`NSSetUncaughtExceptionHandler(_:)`](nssetuncaughtexceptionhandler(__)~752eb0.md) — Changes the top-level error handler.
