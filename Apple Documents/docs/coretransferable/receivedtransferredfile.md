---
title: "ReceivedTransferredFile"
path: /documentation/coretransferable/receivedtransferredfile
url: https://developer.apple.com/documentation/coretransferable/receivedtransferredfile
kind: struct
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# ReceivedTransferredFile

*Structure*

A description of a file from the perspective of the receiver.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct ReceivedTransferredFile
```

## Topics

### Configuring a file transfer

- [`file`](receivedtransferredfile/file.md) — The received file on disk.
- [`isOriginalFile`](receivedtransferredfile/isoriginalfile.md) — A Boolean value that indicates whether the file’s URL points to the original file provided by the sender or to a copy.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### File transfer

- [`FileRepresentation`](filerepresentation.md) — A transfer representation for types that transfer as a file URL.
- [`SentTransferredFile`](senttransferredfile.md) — A description of a file from the perspective of the sender.
