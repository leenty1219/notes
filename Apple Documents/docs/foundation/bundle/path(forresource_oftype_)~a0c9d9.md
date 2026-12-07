---
title: "path(forResource:ofType:)"
path: /documentation/foundation/bundle/path(forresource:oftype:)
url: https://developer.apple.com/documentation/foundation/bundle/path(forresource:oftype:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# path(forResource:ofType:)

*Instance Method*

Returns the full pathname for the resource identified by the specified name and file extension.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func path(forResource name: String?, ofType ext: String?) -> String?
```

## Parameters

- `name`: The name of the resource file.

  If you specify `nil`, the method returns the first resource file it finds with the specified extension.
- `ext`: The filename extension of the file to locate.

  If you specify an empty string or `nil`, the extension is assumed not to exist and the file is the first file encountered that exactly matches `name`.

## Return Value

The full pathname for the resource file, or `nil` if the file could not be located.

## Discussion

The method first looks for a matching resource file in the non-localized resource directory of the specified bundle. If a matching resource file is not found, it then looks in the top level of an available language-specific `.lproj` folder. (The search order for the language-specific folders corresponds to the user’s preferences.) It does not recurse through other subfolders at any of these locations. For more details on how localized resources are found, read [The Bundle Search Pattern](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFBundles/AccessingaBundlesContents/AccessingaBundlesContents.html#//apple_ref/doc/uid/10000123i-CH104-SW7) in [Bundle Programming Guide](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFBundles/Introduction/Introduction.html#//apple_ref/doc/uid/10000123i).

The following code fragment gets the path to a plist within the bundle, and loads it into an `NSDictionary`:

```objc
NSBundle *thisBundle = [NSBundle bundleForClass:[self class]];
if (commonDictionaryPath = [thisBundle pathForResource:@"CommonDictionary" ofType:@"plist"]) {
    theDictionary = [[NSDictionary alloc] initWithContentsOfFile:commonDictionaryPath];
}
```

## See Also

### Finding resource files

- [`url(forResource:withExtension:subdirectory:)`](url(forresource_withextension_subdirectory_)~69097b.md) — Returns the file URL for the resource file identified by the specified name and extension and residing in a given bundle directory.
- [`url(forResource:withExtension:)`](url(forresource_withextension_)~1c53b0.md) — Returns the file URL for the resource identified by the specified name and file extension.
- [`urls(forResourcesWithExtension:subdirectory:)`](urls(forresourceswithextension_subdirectory_)~874223.md) — Returns an array of file URLs for all resources identified by the specified file extension and located in the specified bundle subdirectory.
- [`url(forResource:withExtension:subdirectory:localization:)`](url(forresource_withextension_subdirectory_localization_)~a094a3.md) — Returns the file URL for the resource identified by the specified name and file extension, located in the specified bundle subdirectory, and limited to global resources and those associated with the specified localization.
- [`urls(forResourcesWithExtension:subdirectory:localization:)`](urls(forresourceswithextension_subdirectory_localization_)~753f17.md) — Returns an array containing the file URLs for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, and limited to global resources and those associated with the specified localiza...
- [`url(forResource:withExtension:subdirectory:in:)`](url(forresource_withextension_subdirectory_in_)~d2d560.md) — Creates and returns a file URL for the resource with the specified name and extension in the specified bundle.
- [`urls(forResourcesWithExtension:subdirectory:in:)`](urls(forresourceswithextension_subdirectory_in_)~43cdf0.md) — Returns an array containing the file URLs for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, within the specified bundle.
- [`path(forResource:ofType:inDirectory:)`](path(forresource_oftype_indirectory_)-swift.method~845d66.md) — Returns the full pathname for the resource identified by the specified name and file extension and located in the specified bundle subdirectory.
- [`path(forResource:ofType:inDirectory:forLocalization:)`](path(forresource_oftype_indirectory_forlocalization_)~f21346.md) — Returns the full pathname for the resource identified by the specified name and file extension, located in the specified bundle subdirectory, and limited to global resources and those associated with the specified localization.
- [`paths(forResourcesOfType:inDirectory:)`](paths(forresourcesoftype_indirectory_)-swift.method~67ee9c.md) — Returns an array containing the pathnames for all bundle resources having the specified filename extension and residing in the resource subdirectory.
- [`paths(forResourcesOfType:inDirectory:forLocalization:)`](paths(forresourcesoftype_indirectory_forlocalization_)~48ffcd.md) — Returns an array containing the file for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, and limited to global resources and those associated with the specified localization.
- [`path(forResource:ofType:inDirectory:)`](path(forresource_oftype_indirectory_)-swift.type.method~fd46cf.md) — Returns the full pathname for the resource file identified by the specified name and extension and residing in a given bundle directory.
- [`paths(forResourcesOfType:inDirectory:)`](paths(forresourcesoftype_indirectory_)-swift.type.method~7118bf.md) — Returns an array containing the pathnames for all bundle resources having the specified extension and residing in the bundle directory at the specified path.
