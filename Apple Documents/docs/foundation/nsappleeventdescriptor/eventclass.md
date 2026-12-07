---
title: "eventClass"
path: /documentation/foundation/nsappleeventdescriptor/eventclass
url: https://developer.apple.com/documentation/foundation/nsappleeventdescriptor/eventclass
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# eventClass

*Instance Property*

The event class for the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var eventClass: AEEventClass { get }
```

## Discussion

The event class (a four-character code) for the receiver, or 0 if an error occurs.

The receiver must be an Apple event. An Apple event is identified by its event class and event ID, a pair of four-character codes stored as 32-bit integers. For example, most events in the Standard suite have the four-character code `'core'` (defined as the constant `kAECoreSuite` in `AE.framework`, a subframework of `ApplicationServices.framework`). For more information on event classes and event IDs, see Building an Apple Event in Apple Events Programming Guide.

## See Also

### Working With Apple Event Descriptors

- [`attributeDescriptor(forKeyword:)`](attributedescriptor(forkeyword_)~268aec.md) — Returns a descriptor for the receiver’s Apple event attribute identified by the specified keyword.
- [`eventID`](eventid.md) — The event ID for the receiver.
- [`paramDescriptor(forKeyword:)`](paramdescriptor(forkeyword_)~6fcb79.md) — Returns a descriptor for the receiver’s Apple event parameter identified by the specified keyword.
- [`removeParamDescriptor(withKeyword:)`](removeparamdescriptor(withkeyword_)~d9283a.md) — Removes the receiver’s parameter descriptor identified by the specified keyword.
- [`returnID`](returnid.md) — The receiver’s return ID (the ID for a reply Apple event).
- [`setAttribute(_:forKeyword:)`](setattribute(__forkeyword_)~c69416.md) — Adds a descriptor to the receiver as an attribute identified by the specified keyword.
- [`setParam(_:forKeyword:)`](setparam(__forkeyword_)~8fd3ff.md) — Adds a descriptor to the receiver as an Apple event parameter identified by the specified keyword.
- [`transactionID`](transactionid.md) — The receiver’s transaction ID, if any.
