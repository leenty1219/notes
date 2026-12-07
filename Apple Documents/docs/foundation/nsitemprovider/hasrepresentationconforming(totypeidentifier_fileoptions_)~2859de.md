---
title: "hasRepresentationConforming(toTypeIdentifier:fileOptions:)"
path: /documentation/foundation/nsitemprovider/hasrepresentationconforming(totypeidentifier:fileoptions:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/hasrepresentationconforming(totypeidentifier:fileoptions:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# hasRepresentationConforming(toTypeIdentifier:fileOptions:)

*Instance Method*

Returns a Boolean value indicating whether an item provider contains a data representation conforming to a specified universal type identifier and to specified open-in-place behavior.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func hasRepresentationConforming(toTypeIdentifier typeIdentifier: String, fileOptions: NSItemProviderFileOptions = []) -> Bool
```

## Discussion

To check all registered UTIs for type conformance, pass the value `0` in the `fileOptions` parameter.

## See Also

### Querying the provider’s contents

- [`canLoadObject(ofClass:)`](canloadobject(ofclass_)-3eig9~0d7226.md) — Returns a Boolean value indicating whether an item provider can load objects of a specified class.
- [`canLoadObject(ofClass:)`](canloadobject(ofclass_)-40grc~eebfc9.md) — Returns a Boolean value indicating whether an item provider can load objects of a specified class.
- [`hasItemConformingToTypeIdentifier(_:)`](hasitemconformingtotypeidentifier(__)~e33e8a.md) — Returns a Boolean value indicating whether an item provider contains a data representation conforming to a specified universal type identifier file options parameter with a value of zero.
- [`registeredTypeIdentifiers`](registeredtypeidentifiers.md) — Returns the array of type identifiers for the item provider, in the same order they were registered.
- [`registeredTypeIdentifiers(fileOptions:)`](registeredtypeidentifiers(fileoptions_)~f7a085.md) — Returns an array with a subset of type identifiers for the item provider, according to the specified file options, in the same order they were registered.
