---
title: "dataReader(for:)"
path: /documentation/healthkit/hkattachmentstore/datareader(for:)
url: https://developer.apple.com/documentation/healthkit/hkattachmentstore/datareader(for:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS, watchOS 9.0+"
---

# dataReader(for:)

*Instance Method*

Returns a data reader for the attachment.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS, watchOS 9.0+

```swift
func dataReader(for attachment: HKAttachment) -> HKAttachmentDataReader
```

## Parameters

- `attachment`: An attachment associated with an object in the HealthKit store.

## Discussion

Call this method to access a data reader for the attachment’s contents.

```swift
// Get a data reader for the attachment.
let dataReader = attachmentStore.dataReader(for: myAttachment)
```

You can then read the attachment’s contents from the data reader.

```swift
let data: Data
do {
    data = try await dataReader.data
} catch {
    // Handle the error here.
    fatalError("*** An error occurred while accessing the attachment's data. \(error.localizedDescription) ***")
}

// Use the data here.
```

Alternatively, you can access the file’s contents as an asynchronous sequence of bytes.

```swift
// Asynchronously access the attachment's bytes.
var data = Data()
do {
    for try await byte in dataReader.bytes {
        // Use the bytes here.
        data.append(byte)
    }
} catch {
    // Handle the error here.
    fatalError("*** An error occurred while reading the attachment's data: \(error.localizedDescription) ***")
}
```

## See Also

### Accessing attachments

- [`getAttachments(for:completion:)`](getattachments(for_completion_)~5ac0dd.md) — Returns all the attachments for the specified object.
- [`getData(for:completion:)`](getdata(for_completion_)~b426d6.md) — Returns an attachment’s data.
- [`streamData(for:dataHandler:)`](streamdata(for_datahandler_)~b340c1.md) — Asynchronously returns the attachment’s data.
