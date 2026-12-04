---
title: "HKAttachment"
path: /documentation/healthkit/hkattachment
url: https://developer.apple.com/documentation/healthkit/hkattachment
kind: class
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKAttachment

*Class*

A file that is attached to a sample in the HealthKit store.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class HKAttachment
```

## Overview

To access the attachment’s data, get a data reader from the attachment store for each attachment.

```swift
let attachmentStore = HKAttachmentStore(healthStore: store)

let attachments: [HKAttachment]
do {
    attachments = try await attachmentStore.attachments(for: prescription)
} catch {
    // Handle the error here.
    fatalError("*** An error occurred while accessing the attachments for a prescription: \(error.localizedDescription) ***")
}

// Use the attachments here.
print("*** \(attachments.count) attachments found ***")

for attachment in attachments {

    // Get a data reader for the attachment.
    let dataReader = attachmentStore.dataReader(for:   attachment)

    // Read the data here.
}
```

You can then asynchronously access the whole data object.

```swift
let data: Data
do {
    data = try await dataReader.data
} catch {
    // Handle the error here.
    fatalError("*** An error occurred while accessing the attachment's data. \(error.localizedDescription) ***")
}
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

> **Note**
>
>  You can only add attachments to [`HKVisionPrescription`](hkvisionprescription.md), [`HKGlassesPrescription`](hkglassesprescription.md), and [`HKContactsPrescription`](hkcontactsprescription.md) samples. You can also read attachments from [`clinicalNoteRecord`](hkclinicaltypeidentifier/clinicalnoterecord.md) samples.

## Topics

### Accessing attachment data

- [`name`](hkattachment/name.md) — The name of the attached file.
- [`identifier`](hkattachment/identifier.md) — The universally unique identifier for the attached file.
- [`contentType`](hkattachment/contenttype.md) — The type of data stored in the attached file.
- [`size`](hkattachment/size.md) — The attachment’s size (in bytes).
- [`creationDate`](hkattachment/creationdate.md) — The attachment’s creation date.
- [`metadata`](hkattachment/metadata.md) — Additional data associated with the attachment in the HealthKit store.
- [`HKAttachment.AsyncBytes`](hkattachment/asyncbytes.md) — An asynchronous sequence that returns the attached file as a series of bytes.

### Initializers

- [`init(coder:)`](hkattachment/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [`HKVisionPrescription`](hkvisionprescription.md) — A sample that stores a vision prescription.
- [`HKGlassesPrescription`](hkglassesprescription.md) — A sample that stores a prescription for glasses.
- [`HKContactsPrescription`](hkcontactsprescription.md) — A sample that store a prescription for contacts.

### Attachments

- [`HKAttachmentStore`](hkattachmentstore.md) — The access point for attachments associated with samples in the HealthKit store.
- [`HKAttachmentDataReader`](hkattachmentdatareader.md) — A reader that provides access to an attachment’s data.
