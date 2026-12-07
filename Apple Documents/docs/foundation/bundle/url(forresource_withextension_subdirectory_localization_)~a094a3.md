---
title: "url(forResource:withExtension:subdirectory:localization:)"
path: /documentation/foundation/bundle/url(forresource:withextension:subdirectory:localization:)
url: https://developer.apple.com/documentation/foundation/bundle/url(forresource:withextension:subdirectory:localization:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# url(forResource:withExtension:subdirectory:localization:)

*Instance Method*

Returns the file URL for the resource identified by the specified name and file extension, located in the specified bundle subdirectory, and limited to global resources and those associated with the specified localization.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func url(forResource name: String?, withExtension ext: String?, subdirectory subpath: String?, localization localizationName: String?) -> URL?
```

## Parameters

- `name`: The name of the resource file.

  If you specify `nil`, the method returns the first resource file it finds that matches the remaining criteria.
- `ext`: The filename extension of the file to locate.

  If you specify an empty string or `nil`, the extension is assumed not to exist and the file URL is the first file encountered that exactly matches `name`.
- `subpath`: The name of the bundle subdirectory to search.
- `localizationName`: The language ID for the localization. This parameter should correspond to the name of one of the bundle’s language-specific resource directories without the `.lproj` extension.

## Return Value

The file URL for the resource file or `nil` if the file could not be located.

## Discussion

This method is equivalent to [`urls(forResourcesWithExtension:subdirectory:)`](urls(forresourceswithextension_subdirectory_)~874223.md), except that only nonlocalized resources and those in the language-specific `.lproj` directory specified by `localizationName` are searched.

There should typically be little reason to use this method—see Getting the Current Language and Locale. See also [`preferredLocalizations(from:forPreferences:)`](preferredlocalizations(from_forpreferences_)~3a8752.md) for how to determine what localizations are available.

## See Also

### Finding resource files

- [`url(forResource:withExtension:subdirectory:)`](url(forresource_withextension_subdirectory_)~69097b.md) — Returns the file URL for the resource file identified by the specified name and extension and residing in a given bundle directory.
- [`url(forResource:withExtension:)`](url(forresource_withextension_)~1c53b0.md) — Returns the file URL for the resource identified by the specified name and file extension.
- [`urls(forResourcesWithExtension:subdirectory:)`](urls(forresourceswithextension_subdirectory_)~874223.md) — Returns an array of file URLs for all resources identified by the specified file extension and located in the specified bundle subdirectory.
- [`urls(forResourcesWithExtension:subdirectory:localization:)`](urls(forresourceswithextension_subdirectory_localization_)~753f17.md) — Returns an array containing the file URLs for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, and limited to global resources and those associated with the specified localiza...
- [`url(forResource:withExtension:subdirectory:in:)`](url(forresource_withextension_subdirectory_in_)~d2d560.md) — Creates and returns a file URL for the resource with the specified name and extension in the specified bundle.
- [`urls(forResourcesWithExtension:subdirectory:in:)`](urls(forresourceswithextension_subdirectory_in_)~43cdf0.md) — Returns an array containing the file URLs for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, within the specified bundle.
- [`path(forResource:ofType:)`](path(forresource_oftype_)~a0c9d9.md) — Returns the full pathname for the resource identified by the specified name and file extension.
- [`path(forResource:ofType:inDirectory:)`](path(forresource_oftype_indirectory_)-swift.method~845d66.md) — Returns the full pathname for the resource identified by the specified name and file extension and located in the specified bundle subdirectory.
- [`path(forResource:ofType:inDirectory:forLocalization:)`](path(forresource_oftype_indirectory_forlocalization_)~f21346.md) — Returns the full pathname for the resource identified by the specified name and file extension, located in the specified bundle subdirectory, and limited to global resources and those associated with the specified localization.
- [`paths(forResourcesOfType:inDirectory:)`](paths(forresourcesoftype_indirectory_)-swift.method~67ee9c.md) — Returns an array containing the pathnames for all bundle resources having the specified filename extension and residing in the resource subdirectory.
- [`paths(forResourcesOfType:inDirectory:forLocalization:)`](paths(forresourcesoftype_indirectory_forlocalization_)~48ffcd.md) — Returns an array containing the file for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, and limited to global resources and those associated with the specified localization.
- [`path(forResource:ofType:inDirectory:)`](path(forresource_oftype_indirectory_)-swift.type.method~fd46cf.md) — Returns the full pathname for the resource file identified by the specified name and extension and residing in a given bundle directory.
- [`paths(forResourcesOfType:inDirectory:)`](paths(forresourcesoftype_indirectory_)-swift.type.method~7118bf.md) — Returns an array containing the pathnames for all bundle resources having the specified extension and residing in the bundle directory at the specified path.
