---
title: "ASImportableCredential.Note"
path: /documentation/authenticationservices/asimportablecredential/note
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/note
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASImportableCredential.Note

*Structure*

A piece of text used to store some information about an item.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct Note
```

## Topics

### Creating a note

- [`init(content:)`](note/init(content_)~f6279a.md) — Creates a note instance from the note contents.

### Accessing note properties

- [`content`](note/content.md) — The contents of the note.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Document credential types

- [`ASImportableCredential.note(_:)`](note(__)~9b77ed.md) — A note credential.
