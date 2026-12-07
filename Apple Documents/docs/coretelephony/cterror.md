---
title: "CTError"
path: /documentation/coretelephony/cterror
url: https://developer.apple.com/documentation/coretelephony/cterror
kind: struct
module: Core Telephony
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.10+"
---

# CTError

*Structure*

A type representing a Core Telephony error.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.10+

```swift
struct CTError
```

## Topics

### Getting Error Properties

- [`domain`](cterror/domain.md) — A numeric indication of the error domain.
- [`error`](cterror/error.md) — A code indicating the specific error.

### Identifying Error Domains

- [Error Domains](error-domain-codes.md) — Error domains used by Core Telephony errors.

### Initializers

- [`init()`](cterror/init().md) — Creates a Core Telephony error instance.
- [`init(domain:error:)`](cterror/init(domain_error_)~c02ed0.md) — Creates a Core Telephony error instance with the given values.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
