---
title: "isRecordDescriptor"
path: /documentation/foundation/nsappleeventdescriptor/isrecorddescriptor
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/isrecorddescriptor
kind: property
module: Foundation
platforms: "macOS 10.11+"
---

# isRecordDescriptor

*Instance Property*

Returns whether or not the receiver is a record-like descriptor.

**Availability:** macOS 10.11+

```swift
var isRecordDescriptor: Bool { get }
```

## Discussion

Record-like descriptors function as records, but may have a `descriptorType` other than `typeAERecord`, such as `typeObjectSpecifier`.
