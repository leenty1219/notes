---
title: "loadNibNamed(_:owner:topLevelObjects:)"
path: /documentation/foundation/bundle/loadnibnamed(_:owner:toplevelobjects:)
url: https://developer.apple.com/documentation/foundation/bundle/loadnibnamed(_:owner:toplevelobjects:)
kind: method
module: Foundation
platforms: "macOS 10.8+"
---

# loadNibNamed(_:owner:topLevelObjects:)

*Instance Method*

Loads a nib from the bundle with the specified file name and owner.

**Availability:** macOS 10.8+

```swift
func loadNibNamed(_ nibName: NSNib.Name, owner: Any?, topLevelObjects: AutoreleasingUnsafeMutablePointer<NSArray?>?) -> Bool
```

## Parameters

- `nibName`: The name of the nib.
- `owner`: The object that will be the nib’s owner.
- `topLevelObjects`: This by-reference parameter is populated with the top level objects of the nib.

## Return Value

[`true`](../../swift/true.md) if the nib file was loaded successfully; otherwise, [`false`](../../swift/false.md).

## Discussion

Unlike legacy methods, the objects adhere to the standard cocoa memory management rules; it is necessary to keep a strong reference to them by using IBOutlets or holding a reference to the array to prevent the nib contents from being deallocated.

Outlets to top-level objects should be strong references to demonstrate ownership and prevent deallocation.

For more information on Nibs, see [`NSNib`](../../appkit/nsnib.md).

## See Also

### Loading nib files

- [`loadNibNamed(_:owner:options:)`](loadnibnamed(__owner_options_)~3dc30e.md) — Unarchives the contents of a nib file located in the receiver’s bundle.
