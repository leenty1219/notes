---
title: "getData(for:completion:)"
path: /documentation/healthkit/hkattachmentstore/getdata(for:completion:)
url: https://developer.apple.com/documentation/healthkit/hkattachmentstore/getdata(for:completion:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# getData(for:completion:)

*Instance Method*

Returns an attachment’s data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
func getData(for attachment: HKAttachment, completion: @escaping (Data?, (any Error)?) -> Void) -> Progress
```

## Parameters

- `attachment`: An attachment associated with an object in the HealthKit store.
- `completion`: A completion handler that the system calls to return the data. This handler takes the following parameters:

  - **attachmentData**: A [`Data`](../../foundation/data.md) object that contains the attachment’s contents. If an error occurs, the system sets this parameter to `nil`.
- **error**: If an error occurred, this parameter contains information about the error. Otherwise, it’s `nil`.

## Discussion

Call this method to read the attachment’s contents directly from the attachment store.

```swift
let progress = attachmentStore.getData(for: myAttachment) { data, error in
    if let error {
        // Handle the error here.
        fatalError("*** An error occurred while accessing the attachment's data. \(error.localizedDescription) ***")
    }
    
    // Use the data here.
}

// Monitor the progress here.
```

## See Also

### Accessing attachments

- [`getAttachments(for:completion:)`](getattachments(for_completion_)~5ac0dd.md) — Returns all the attachments for the specified object.
- [`dataReader(for:)`](datareader(for_)~6a432a.md) — Returns a data reader for the attachment.
- [`streamData(for:dataHandler:)`](streamdata(for_datahandler_)~b340c1.md) — Asynchronously returns the attachment’s data.
