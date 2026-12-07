---
title: "HKAttachmentStore"
path: /documentation/healthkit/hkattachmentstore
url: https://developer.apple.com/documentation/healthkit/hkattachmentstore
kind: class
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKAttachmentStore

*Class*

The access point for attachments associated with samples in the HealthKit store.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class HKAttachmentStore
```

## Overview

Use an [`HKAttachmentStore`](hkattachmentstore.md) object to manage attachments for samples that your app has saved to the HealthKit store.

## Topics

### Creating an attachment store

- [`init(healthStore:)`](hkattachmentstore/init(healthstore_)~32a058.md) — Creates an attachment store for the provided HealthKit store.

### Adding attachments

- [`addAttachment(to:name:contentType:url:metadata:)`](hkattachmentstore/addattachment(to_name_contenttype_url_metadata_)~584b41.md) — Asynchronously adds an attachment to the specified object.
- [`addAttachment(to:name:contentType:url:metadata:completion:)`](hkattachmentstore/addattachment(to_name_contenttype_url_metadata_completion_)~88bd9c.md) — Adds an attachment to the specified object.

### Accessing attachments

- [`getAttachments(for:completion:)`](hkattachmentstore/getattachments(for_completion_)~5ac0dd.md) — Returns all the attachments for the specified object.
- [`dataReader(for:)`](hkattachmentstore/datareader(for_)~6a432a.md) — Returns a data reader for the attachment.
- [`getData(for:completion:)`](hkattachmentstore/getdata(for_completion_)~b426d6.md) — Returns an attachment’s data.
- [`streamData(for:dataHandler:)`](hkattachmentstore/streamdata(for_datahandler_)~b340c1.md) — Asynchronously returns the attachment’s data.

### Removing attachments

- [`removeAttachment(_:from:completion:)`](hkattachmentstore/removeattachment(__from_completion_)~0cf0a4.md) — Removes the specified attachment.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Attachments

- [`HKAttachment`](hkattachment.md) — A file that is attached to a sample in the HealthKit store.
- [`HKAttachmentDataReader`](hkattachmentdatareader.md) — A reader that provides access to an attachment’s data.
