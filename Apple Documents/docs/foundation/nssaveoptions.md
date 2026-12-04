---
title: "NSSaveOptions"
path: /documentation/foundation/nssaveoptions
url: https://developer.apple.com/documentation/foundation/nssaveoptions
kind: enum
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSSaveOptions

*Enumeration*

The [`saveOptions`](nsclosecommand/saveoptions.md) method returns one of the following constants to indicate how to deal with saving any modified documents:

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
enum NSSaveOptions
```

## Topics

### Constants

- [`NSSaveOptions.yes`](nssaveoptions/yes.md) — Indicates a modified document should be saved on closing without asking the user.
- [`NSSaveOptions.no`](nssaveoptions/no.md) — Indicates a modified document should not be saved on closing.
- [`NSSaveOptions.ask`](nssaveoptions/ask.md) — Indicates the user should be asked before saving any modified documents on closing. When no option is specified, this is the default.

### Initializers

- [`init(rawValue:)`](nssaveoptions/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
