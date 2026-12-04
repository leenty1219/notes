---
title: "getAttachments(for:completion:)"
path: /documentation/healthkit/hkattachmentstore/getattachments(for:completion:)
url: https://developer.apple.com/documentation/healthkit/hkattachmentstore/getattachments(for:completion:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# getAttachments(for:completion:)

*Instance Method*

Returns all the attachments for the specified object.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
func getAttachments(for object: HKObject, completion: @escaping @Sendable ([HKAttachment]?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func attachments(for object: HKObject) async throws -> [HKAttachment]
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `object`: An object from the HealthKit store.
- `completion`: A completion handler that the system calls to return the attachment. This handler takes the following parameters:

  - **attachments**: An array of attachments. If an error occurs, the system sets this parameter to `nil`.
- **error**: If an error occurred, this parameter contains information about the error. Otherwise, it’s `nil`.

## Discussion

Call this method to get all the attachments for the specified object.

```swift
let attachments: [HKAttachment]
do {
    attachments = try await attachmentStore.attachments(for: prescription)
} catch {
    // Handle the error here.
    fatalError("*** An error occurred while accessing the attachments for a prescription: \(error.localizedDescription) ***")
}

// Use the attachments here.
```

## See Also

### Accessing attachments

- [`dataReader(for:)`](datareader(for_)~6a432a.md) — Returns a data reader for the attachment.
- [`getData(for:completion:)`](getdata(for_completion_)~b426d6.md) — Returns an attachment’s data.
- [`streamData(for:dataHandler:)`](streamdata(for_datahandler_)~b340c1.md) — Asynchronously returns the attachment’s data.
