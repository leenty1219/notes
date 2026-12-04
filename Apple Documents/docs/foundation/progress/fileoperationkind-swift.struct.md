---
title: "Progress.FileOperationKind"
path: /documentation/foundation/progress/fileoperationkind-swift.struct
url: https://developer.apple.com/documentation/foundation/progress/fileoperationkind-swift.struct
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Progress.FileOperationKind

*Structure*

The kind of file operation.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct FileOperationKind
```

## Discussion

When tracking file operations with the progress [`kind`](kind.md) set to [`file`](../progresskind/file.md), provide a value for the [`fileOperationKindKey`](../progressuserinfokey/fileoperationkindkey.md) in the user info dictionary.

To specify the kind of file operation, provide one of the following values:

- [`copying`](fileoperationkind-swift.struct/copying.md)
- [`decompressingAfterDownloading`](fileoperationkind-swift.struct/decompressingafterdownloading.md)
- [`downloading`](fileoperationkind-swift.struct/downloading.md)
- [`uploading`](fileoperationkind-swift.struct/uploading.md)
- [`receiving`](fileoperationkind-swift.struct/receiving.md)

## Topics

### Creating Kinds of File Operation

- [`init(_:)`](fileoperationkind-swift.struct/init(__)~00a2b9.md) — Creates a new kind of file operation using the specified string.
- [`init(rawValue:)`](fileoperationkind-swift.struct/init(rawvalue_)~856649.md) — Creates a new kind of file operation using the raw value of a string you specify.

### Recognizing Kinds of File Operations

- [`copying`](fileoperationkind-swift.struct/copying.md) — The progress is tracking the copying of a file from source to destination.
- [`decompressingAfterDownloading`](fileoperationkind-swift.struct/decompressingafterdownloading.md) — The progress is tracking file decompression after a download.
- [`downloading`](fileoperationkind-swift.struct/downloading.md) — The progress is tracking a file download operation.
- [`uploading`](fileoperationkind-swift.struct/uploading.md) — The progress is tracking a file upload operation.
- [`receiving`](fileoperationkind-swift.struct/receiving.md) — The progress is tracking the receipt of a file from another source.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting File Operation Progress Information

- [`fileOperationKind`](fileoperationkind-swift.property.md) — The kind of file operation for the progress object.
- [`fileURL`](fileurl.md) — A URL that represents the file for the current progress object.
- [`fileTotalCount`](filetotalcount.md) — The total number of files for a file progress object.
- [`fileCompletedCount`](filecompletedcount.md) — The number of completed files for a file progress object.
