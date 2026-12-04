---
title: "setParam(_:forKeyword:)"
path: /documentation/foundation/nsappleeventdescriptor/setparam(_:forkeyword:)
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/setparam(_:forkeyword:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# setParam(_:forKeyword:)

*Instance Method*

Adds a descriptor to the receiver as an Apple event parameter identified by the specified keyword.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func setParam(_ descriptor: NSAppleEventDescriptor, forKeyword keyword: AEKeyword)
```

## Parameters

- `descriptor`: The parameter descriptor to add to the receiver.
- `keyword`: A keyword (a four-character code) that identifies the parameter descriptor to add. If a descriptor with that keyword already exists in the receiver, it is replaced.

## Discussion

The receiver must be an Apple event or Apple event record, both of which can contain parameters.

## See Also

### Working With Apple Event Descriptors

- [`attributeDescriptor(forKeyword:)`](attributedescriptor(forkeyword_)~268aec.md) — Returns a descriptor for the receiver’s Apple event attribute identified by the specified keyword.
- [`eventClass`](eventclass.md) — The event class for the receiver.
- [`eventID`](eventid.md) — The event ID for the receiver.
- [`paramDescriptor(forKeyword:)`](paramdescriptor(forkeyword_)~6fcb79.md) — Returns a descriptor for the receiver’s Apple event parameter identified by the specified keyword.
- [`removeParamDescriptor(withKeyword:)`](removeparamdescriptor(withkeyword_)~d9283a.md) — Removes the receiver’s parameter descriptor identified by the specified keyword.
- [`returnID`](returnid.md) — The receiver’s return ID (the ID for a reply Apple event).
- [`setAttribute(_:forKeyword:)`](setattribute(__forkeyword_)~c69416.md) — Adds a descriptor to the receiver as an attribute identified by the specified keyword.
- [`transactionID`](transactionid.md) — The receiver’s transaction ID, if any.
