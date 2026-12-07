---
title: "initWithTemplate:"
path: /documentation/avkit/avinterfacemetadata/initwithtemplate:
url: https://developer.apple.com/documentation/avkit/avinterfacemetadata/initwithtemplate:
kind: method
module: AVKit
---

# initWithTemplate:

*Instance Method*

Initializes a new metadata object by copying values from a metadata template.

```occ
- (instancetype) initWithTemplate:(AVInterfaceMetadataTemplate *) metadataTemplate;
```

## Parameters

- `metadataTemplate`: The metadata template to copy values from. If nil, returns a metadata object with default values.

## Discussion

This initializer creates an immutable `AVInterfaceMetadata` instance from a mutable `AVInterfaceMetadataTemplate`, providing a convenient way to convert configured template data into stable metadata for playback interfaces.

All properties from the template are copied into the new metadata object, creating an independent immutable snapshot of the template’s current state. Subsequent changes to the template will not affect the created metadata object.
