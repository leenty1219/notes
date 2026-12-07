---
title: "addAttachment(to:name:contentType:url:metadata:completion:)"
path: /documentation/healthkit/hkattachmentstore/addattachment(to:name:contenttype:url:metadata:completion:)
url: https://developer.apple.com/documentation/healthkit/hkattachmentstore/addattachment(to:name:contenttype:url:metadata:completion:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS, watchOS 9.0+"
---

# addAttachment(to:name:contentType:url:metadata:completion:)

*Instance Method*

Adds an attachment to the specified object.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS, watchOS 9.0+

```swift
@preconcurrency func addAttachment(to object: HKObject, name: String, contentType: UTType, url: URL, metadata: [String : Any] = [:], completion: @escaping @Sendable (HKAttachment?, (any Error)?) -> Void)
```

## Parameters

- `object`: An object stored in the HealthKit store.
- `name`: The filename for the attachment.
- `contentType`: The type of data stored in the attachment.
- `url`: The url for the attachment. This must be a local file url.
- `metadata`: Additional data associated with the attachment.
- `completion`: A completion handler that the system calls after adding the attachment. This handler takes the following parameters:

  - **attachment**: An object that represents the attachment. If an error occurred, the system sets this parameter to `nil`.
- **error**: If an error occurred, this parameter contains information about the error. Otherwise, it’s `nil`.

## Discussion

Use this method to add an attachment to an object in the HealthKit store. You can add more than one attachment to the specified object.

To add an attachment, start by creating an attachment store.

```swift
// Get the attachment store.
let attachmentStore = HKAttachmentStore(healthStore: store)
```

Next, add the attachment to an object that you’ve already saved to the HealthKit store.

```swift
// Get the attachment store.
let attachmentStore = HKAttachmentStore(healthStore: store)

// Attach the image to the sample.
attachmentStore.addAttachment(to: prescription,
                              name: "Glasses Prescription",
                              contentType: type,
                              url: url) { attachment, error in
    
    if let error {
        // Handle the error here.
        fatalError("*** An error occurred while adding the attachment: \(error.localizedDescription) ***")
    }
}
```

You can only add attachments to [`HKVisionPrescription`](../hkvisionprescription.md), [`HKGlassesPrescription`](../hkglassesprescription.md), and [`HKContactsPrescription`](../hkcontactsprescription.md) samples. The attachment must be a static image or PDF (no videos or GIFs). HealthKit supports attaching Live Photos, however it automatically selects and attaches the key photo.

## See Also

### Adding attachments

- [`addAttachment(to:name:contentType:url:metadata:)`](addattachment(to_name_contenttype_url_metadata_)~584b41.md) — Asynchronously adds an attachment to the specified object.
