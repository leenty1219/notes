---
title: "attributeDescriptor(forKeyword:)"
path: /documentation/foundation/nsappleeventdescriptor/attributedescriptor(forkeyword:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/attributedescriptor(forkeyword:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# attributeDescriptor(forKeyword:)

*Instance Method*

Returns a descriptor for the receiver’s Apple event attribute identified by the specified keyword.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func attributeDescriptor(forKeyword keyword: AEKeyword) -> NSAppleEventDescriptor?
```

## Parameters

- `keyword`: A keyword (a four-character code) that identifies the descriptor to obtain.

## Return Value

The attribute descriptor for the specified keyword, or `nil` if an error occurs.

## Discussion

The receiver must be an Apple event.

## See Also

### Working With Apple Event Descriptors

- [`eventClass`](eventclass.md) — The event class for the receiver.
- [`eventID`](eventid.md) — The event ID for the receiver.
- [`paramDescriptor(forKeyword:)`](paramdescriptor(forkeyword_)~6fcb79.md) — Returns a descriptor for the receiver’s Apple event parameter identified by the specified keyword.
- [`removeParamDescriptor(withKeyword:)`](removeparamdescriptor(withkeyword_)~d9283a.md) — Removes the receiver’s parameter descriptor identified by the specified keyword.
- [`returnID`](returnid.md) — The receiver’s return ID (the ID for a reply Apple event).
- [`setAttribute(_:forKeyword:)`](setattribute(__forkeyword_)~c69416.md) — Adds a descriptor to the receiver as an attribute identified by the specified keyword.
- [`setParam(_:forKeyword:)`](setparam(__forkeyword_)~8fd3ff.md) — Adds a descriptor to the receiver as an Apple event parameter identified by the specified keyword.
- [`transactionID`](transactionid.md) — The receiver’s transaction ID, if any.
