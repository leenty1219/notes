---
title: "registeredTypeIdentifiers"
path: /documentation/foundation/nsitemprovider/registeredtypeidentifiers
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registeredtypeidentifiers
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# registeredTypeIdentifiers

*Instance Property*

Returns the array of type identifiers for the item provider, in the same order they were registered.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var registeredTypeIdentifiers: [String] { get }
```

## See Also

### Querying the provider’s contents

- [`canLoadObject(ofClass:)`](canloadobject(ofclass_)-3eig9~0d7226.md) — Returns a Boolean value indicating whether an item provider can load objects of a specified class.
- [`canLoadObject(ofClass:)`](canloadobject(ofclass_)-40grc~eebfc9.md) — Returns a Boolean value indicating whether an item provider can load objects of a specified class.
- [`hasItemConformingToTypeIdentifier(_:)`](hasitemconformingtotypeidentifier(__)~e33e8a.md) — Returns a Boolean value indicating whether an item provider contains a data representation conforming to a specified universal type identifier file options parameter with a value of zero.
- [`hasRepresentationConforming(toTypeIdentifier:fileOptions:)`](hasrepresentationconforming(totypeidentifier_fileoptions_)~2859de.md) — Returns a Boolean value indicating whether an item provider contains a data representation conforming to a specified universal type identifier and to specified open-in-place behavior.
- [`registeredTypeIdentifiers(fileOptions:)`](registeredtypeidentifiers(fileoptions_)~f7a085.md) — Returns an array with a subset of type identifiers for the item provider, according to the specified file options, in the same order they were registered.
