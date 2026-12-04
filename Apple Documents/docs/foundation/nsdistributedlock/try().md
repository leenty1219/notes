---
title: "try()"
path: /documentation/foundation/nsdistributedlock/try()
url: https://developer.apple.com/documentation/foundation/nsdistributedlock/try()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# try()

*Instance Method*

Attempts to acquire the receiver and immediately returns a Boolean value that indicates whether the attempt was successful.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func `try`() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the attempt to acquire the receiver was successful, otherwise [`false`](../../swift/false.md).

## Discussion

Raises `NSGenericException` if a file-system error occurs.

## See Also

### Related Documentation

- [`unlock()`](unlock().md) — Relinquishes the receiver.
