---
title: "canLoadObject(ofClass:)"
path: /documentation/foundation/nsitemprovider/canloadobject(ofclass:)-40grc
url: https://developer.apple.com/documentation/foundation/nsitemprovider/canloadobject(ofclass:)-40grc
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 11.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# canLoadObject(ofClass:)

*Instance Method*

Returns a Boolean value indicating whether an item provider can load objects of a specified class.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 11.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func canLoadObject<T>(ofClass: T.Type) -> Bool where T : _ObjectiveCBridgeable, T._ObjectiveCType : NSItemProviderReading
```

## Parameters

- `ofClass`: The object class for comparison.

## See Also

### Querying the provider’s contents

- [`canLoadObject(ofClass:)`](canloadobject(ofclass_)-3eig9~0d7226.md) — Returns a Boolean value indicating whether an item provider can load objects of a specified class.
- [`hasItemConformingToTypeIdentifier(_:)`](hasitemconformingtotypeidentifier(__)~e33e8a.md) — Returns a Boolean value indicating whether an item provider contains a data representation conforming to a specified universal type identifier file options parameter with a value of zero.
- [`hasRepresentationConforming(toTypeIdentifier:fileOptions:)`](hasrepresentationconforming(totypeidentifier_fileoptions_)~2859de.md) — Returns a Boolean value indicating whether an item provider contains a data representation conforming to a specified universal type identifier and to specified open-in-place behavior.
- [`registeredTypeIdentifiers`](registeredtypeidentifiers.md) — Returns the array of type identifiers for the item provider, in the same order they were registered.
- [`registeredTypeIdentifiers(fileOptions:)`](registeredtypeidentifiers(fileoptions_)~f7a085.md) — Returns an array with a subset of type identifiers for the item provider, according to the specified file options, in the same order they were registered.
