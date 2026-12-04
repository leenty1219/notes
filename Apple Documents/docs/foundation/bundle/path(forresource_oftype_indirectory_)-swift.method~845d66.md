---
title: "path(forResource:ofType:inDirectory:)"
path: /documentation/foundation/bundle/path(forresource:oftype:indirectory:)-swift.method
url: https://developer.apple.com/documentation/foundation/bundle/path(forresource:oftype:indirectory:)-swift.method
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# path(forResource:ofType:inDirectory:)

*Instance Method*

Returns the full pathname for the resource identified by the specified name and file extension and located in the specified bundle subdirectory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func path(forResource name: String?, ofType ext: String?, inDirectory subpath: String?) -> String?
```

## Parameters

- `name`: The name of the resource file.

  If you specify `nil`, the method returns the first resource file it finds that matches the remaining criteria.
- `ext`: The filename extension of the files to locate.

  If you specify an empty string or `nil`, all the files in `subpath` and its subdirectories are returned. If an extension is provided the subdirectories are not searched.
- `subpath`: The name of the bundle subdirectory.

## Return Value

The full pathname for the resource file, or `nil` if the file could not be located.

## Discussion

If `subpath` is `nil`, this method searches the top-level nonlocalized resource directory and the top-level of any language-specific directories. (In macOS, the top-level nonlocalized resource directory is typically called `Resources` but in iOS, it is the main bundle directory.) For example, suppose you have a Mac app with a modern bundle and you specify `@"Documentation"` for the `subpath` parameter. This method would first look in the `Contents/Resources/Documentation` directory of the bundle, followed by the `Documentation` subdirectories of each language-specific `.lproj` directory.

Whether this method recurses through subdirectories is dependent on the `extension` parameter. If `nil` or an empty string it will recurse, otherwise, it does not. (The search order for the language-specific directories corresponds to the user’s preferences.) For details on how localized resources are found, read [The Bundle Search Pattern](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFBundles/AccessingaBundlesContents/AccessingaBundlesContents.html#//apple_ref/doc/uid/10000123i-CH104-SW7) in [Bundle Programming Guide](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFBundles/Introduction/Introduction.html#//apple_ref/doc/uid/10000123i).

## See Also

### Related Documentation

- [`localizedString(forKey:value:table:)`](localizedstring(forkey_value_table_)~827c4c.md) — Returns a localized version of the string designated by the specified key and residing in the specified table.

### Finding resource files

- [`url(forResource:withExtension:subdirectory:)`](url(forresource_withextension_subdirectory_)~69097b.md) — Returns the file URL for the resource file identified by the specified name and extension and residing in a given bundle directory.
- [`url(forResource:withExtension:)`](url(forresource_withextension_)~1c53b0.md) — Returns the file URL for the resource identified by the specified name and file extension.
- [`urls(forResourcesWithExtension:subdirectory:)`](urls(forresourceswithextension_subdirectory_)~874223.md) — Returns an array of file URLs for all resources identified by the specified file extension and located in the specified bundle subdirectory.
- [`url(forResource:withExtension:subdirectory:localization:)`](url(forresource_withextension_subdirectory_localization_)~a094a3.md) — Returns the file URL for the resource identified by the specified name and file extension, located in the specified bundle subdirectory, and limited to global resources and those associated with the specified localization.
- [`urls(forResourcesWithExtension:subdirectory:localization:)`](urls(forresourceswithextension_subdirectory_localization_)~753f17.md) — Returns an array containing the file URLs for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, and limited to global resources and those associated with the specified localiza...
- [`url(forResource:withExtension:subdirectory:in:)`](url(forresource_withextension_subdirectory_in_)~d2d560.md) — Creates and returns a file URL for the resource with the specified name and extension in the specified bundle.
- [`urls(forResourcesWithExtension:subdirectory:in:)`](urls(forresourceswithextension_subdirectory_in_)~43cdf0.md) — Returns an array containing the file URLs for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, within the specified bundle.
- [`path(forResource:ofType:)`](path(forresource_oftype_)~a0c9d9.md) — Returns the full pathname for the resource identified by the specified name and file extension.
- [`path(forResource:ofType:inDirectory:forLocalization:)`](path(forresource_oftype_indirectory_forlocalization_)~f21346.md) — Returns the full pathname for the resource identified by the specified name and file extension, located in the specified bundle subdirectory, and limited to global resources and those associated with the specified localization.
- [`paths(forResourcesOfType:inDirectory:)`](paths(forresourcesoftype_indirectory_)-swift.method~67ee9c.md) — Returns an array containing the pathnames for all bundle resources having the specified filename extension and residing in the resource subdirectory.
- [`paths(forResourcesOfType:inDirectory:forLocalization:)`](paths(forresourcesoftype_indirectory_forlocalization_)~48ffcd.md) — Returns an array containing the file for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, and limited to global resources and those associated with the specified localization.
- [`path(forResource:ofType:inDirectory:)`](path(forresource_oftype_indirectory_)-swift.type.method~fd46cf.md) — Returns the full pathname for the resource file identified by the specified name and extension and residing in a given bundle directory.
- [`paths(forResourcesOfType:inDirectory:)`](paths(forresourcesoftype_indirectory_)-swift.type.method~7118bf.md) — Returns an array containing the pathnames for all bundle resources having the specified extension and residing in the bundle directory at the specified path.
