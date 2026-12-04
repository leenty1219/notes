---
title: "SentTransferredFile"
path: /documentation/coretransferable/senttransferredfile
url: https://developer.apple.com/documentation/coretransferable/senttransferredfile
kind: struct
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# SentTransferredFile

*Structure*

A description of a file from the perspective of the sender.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct SentTransferredFile
```

## Topics

### Configuring a file transfer

- [`init(_:allowAccessingOriginalFile:)`](senttransferredfile/init(__allowaccessingoriginalfile_)~a7819b.md) — Creates a description of a file from the perspective of the sender.
- [`file`](senttransferredfile/file.md) — A URL that describes the location of the file.
- [`allowAccessingOriginalFile`](senttransferredfile/allowaccessingoriginalfile.md) — A Boolean value that indicates whether the receiver can read and write the original file. When set to `false`, the receiver can only gain access to a copy of the file.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### File transfer

- [`FileRepresentation`](filerepresentation.md) — A transfer representation for types that transfer as a file URL.
- [`ReceivedTransferredFile`](receivedtransferredfile.md) — A description of a file from the perspective of the receiver.
