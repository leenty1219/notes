---
title: "withExportedFile(contentType:fileHandler:)"
path: /documentation/coretransferable/transferable/withexportedfile(contenttype:filehandler:)
url: https://developer.apple.com/documentation/coretransferable/transferable/withexportedfile(contenttype:filehandler:)
kind: method
module: Core Transferable
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+"
---

# withExportedFile(contentType:fileHandler:)

*Instance Method*

Using the type’s `Transferable` conformance implementation, exports a value by writing it to disk and removes when not needed.

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, tvOS 18.2+, visionOS 2.2+, watchOS 11.2+

```swift
func withExportedFile<Result>(contentType: UTType?, fileHandler: (URL) async throws -> Result) async throws -> Result
```

## Parameters

- `contentType`: A content type of the requested file. If the content type is not provided, CoreTransferable creates a file from the first `TransferRepresentation` that supports export.
- `fileHandler`: A closure that accepts a file URL as a parameter. The file is written to a temporary destination and removed after the closure returns.

## Discussion

This converts a [`Transferable`](../transferable.md) item into a temporary file, and removes it after `fileHandler` closure returns. The default implementation of this function is available to all types that conform to `Transferable` protocol.
