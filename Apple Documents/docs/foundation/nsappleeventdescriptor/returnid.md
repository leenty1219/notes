---
title: "returnID"
path: /documentation/foundation/nsappleeventdescriptor/returnid
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/returnid
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# returnID

*Instance Property*

The receiver’s return ID (the ID for a reply Apple event).

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var returnID: AEReturnID { get }
```

## Discussion

The receiver’s return ID (an integer value), or 0 if an error occurs.

The receiver must be an Apple event.

## See Also

### Working With Apple Event Descriptors

- [`attributeDescriptor(forKeyword:)`](attributedescriptor(forkeyword_)~268aec.md) — Returns a descriptor for the receiver’s Apple event attribute identified by the specified keyword.
- [`eventClass`](eventclass.md) — The event class for the receiver.
- [`eventID`](eventid.md) — The event ID for the receiver.
- [`paramDescriptor(forKeyword:)`](paramdescriptor(forkeyword_)~6fcb79.md) — Returns a descriptor for the receiver’s Apple event parameter identified by the specified keyword.
- [`removeParamDescriptor(withKeyword:)`](removeparamdescriptor(withkeyword_)~d9283a.md) — Removes the receiver’s parameter descriptor identified by the specified keyword.
- [`setAttribute(_:forKeyword:)`](setattribute(__forkeyword_)~c69416.md) — Adds a descriptor to the receiver as an attribute identified by the specified keyword.
- [`setParam(_:forKeyword:)`](setparam(__forkeyword_)~8fd3ff.md) — Adds a descriptor to the receiver as an Apple event parameter identified by the specified keyword.
- [`transactionID`](transactionid.md) — The receiver’s transaction ID, if any.
