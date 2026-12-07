---
title: "CFURL"
path: /documentation/corefoundation/cfurl
url: https://developer.apple.com/documentation/corefoundation/cfurl
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFURL

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFURL
```

## Overview

The `CFURL` opaque type provides facilities for creating, parsing, and dereferencing URL strings. `CFURL` is useful to applications that need to use URLs to access resources, including local files.

A `CFURL` object is composed of two parts—a base URL, which can be `NULL`, and a string that is resolved relative to the base URL. A `CFURL` object whose string is fully resolved without a base URL is considered absolute; all others are considered relative.

`CFURL` is “toll-free bridged” with its Cocoa Foundation counterpart, [`NSURL`](../foundation/nsurl.md). This means that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. In other words, in a method where you see an `NSURL *` parameter, you can pass in a `CFURLRef`, and in a function where you see a `CFURLRef` parameter, you can pass in an `NSURL` instance. This also applies to concrete subclasses of `NSURL`. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

Starting in OS X v10.6, the `CFURL` opaque type provides a facility for creating and using bookmarks. A *bookmark* provides a persistent reference to a file-system resource. When you resolve a bookmark, you obtain a URL to the resource’s current location. A bookmark’s association with a file-system resource (typically a file or folder) usually continues to work if the user moves or renames the resource, or if the user relaunches your app or restarts the system.

In a macOS app that adopts App Sandbox, to gain persistent access to a file-system resource you must use a *security-scoped bookmark*. Such a bookmark preserves, across app launches, a user’s intent to give your app access to a resource. For details on how this works, including information on the entitlements you need in your Xcode project, read [Security-Scoped Bookmarks and Persistent Resource Access](https://developer.apple.com/library/archive/documentation/Security/Conceptual/AppSandboxDesignGuide/AppSandboxInDepth/AppSandboxInDepth.html#//apple_ref/doc/uid/TP40011183-CH3-SW16) in [App Sandbox Design Guide](https://developer.apple.com/library/archive/documentation/Security/Conceptual/AppSandboxDesignGuide/AboutAppSandbox/AboutAppSandbox.html#//apple_ref/doc/uid/TP40011183).

When you resolve a security-scoped bookmark, you get a security-scoped URL. The file system resource that the URL points to is not available for use inside your app’s sandbox until you call the [`CFURLStartAccessingSecurityScopedResource(_:)`](cfurlstartaccessingsecurityscopedresource(__)~b08613.md) function (or its Cocoa equivalent, the [`startAccessingSecurityScopedResource()`](../foundation/nsurl/startaccessingsecurityscopedresource().md) method) on the URL.

When you no longer need access to a resource that you obtained using security scope (typically, after you close the resource) you must call the [`CFURLStopAccessingSecurityScopedResource(_:)`](cfurlstopaccessingsecurityscopedresource(__)~dc130d.md) method (or its Cocoa equivalent, the [`stopAccessingSecurityScopedResource()`](../foundation/nsurl/stopaccessingsecurityscopedresource().md) method) on the resource’s URL.

> **Warning**
>
>  You must balance every call to the [`CFURLStartAccessingSecurityScopedResource(_:)`](cfurlstartaccessingsecurityscopedresource(__)~b08613.md) method with a corresponding call to the [`CFURLStopAccessingSecurityScopedResource(_:)`](cfurlstopaccessingsecurityscopedresource(__)~dc130d.md) method. If you fail to relinquish your access when you no longer need a file-system resource, your app leaks kernel resources. If sufficient kernel resources are leaked, your app loses its ability to add file-system locations to its sandbox, such as via Powerbox or security-scoped bookmarks, until relaunched.

The functions for using security-scoped bookmarks are described in this document in Working with Bookmark Data. For a general introduction to using bookmarks in macOS, read [Locating Files Using Bookmarks](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/AccessingFilesandDirectories/AccessingFilesandDirectories.html#//apple_ref/doc/uid/TP40010672-CH3-SW10) in [File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40010672).

When you copy a security-scoped URL (as obtained from a security-scoped bookmark), the copy has the security scope of the original. You gain access to the file-system resource (that the URL points to) just as you would with the original URL: by calling the [`CFURLStartAccessingSecurityScopedResource(_:)`](cfurlstartaccessingsecurityscopedresource(__)~b08613.md) function (or its Cocoa equivalent).

If you need a security-scoped URL’s path as a string value (as provided by the [`CFURLGetString(_:)`](cfurlgetstring(__)~c677d2.md) function), such as to provide to an API that requires a string value, obtain the path from the URL as needed. Note, however, that a string-based path obtained from a security-scoped URL *does not* have security scope and you cannot use that string to obtain access a security-scoped resource.

`CFURL` fails to create an object if the string passed is not well-formed (that is, if it does not comply with RFC 2396). Examples of cases that will not succeed are strings containing space characters and high-bit characters. If a function fails to create a `CFURL` object, it returns `NULL`, which you must be prepared to handle. If you create `CFURL` objects using file system paths, you should use the [`CFURLCreateFromFileSystemRepresentation(_:_:_:_:)`](cfurlcreatefromfilesystemrepresentation(________)~ec71e6.md) and [`CFURLCreateFromFileSystemRepresentationRelativeToBase(_:_:_:_:_:)`](cfurlcreatefromfilesystemrepresentationrelativetobase(__________)~bd0dd8.md) functions, which handle the subtle differences between URL paths and file system paths.

For functions that read and write data from a URL, see [Core Foundation URL Access Utilities](core-foundation-url-access-utilities.md)

## Topics

### Creating a CFURL

- [`CFURLCopyAbsoluteURL(_:)`](cfurlcopyabsoluteurl(__)~83b629.md) — Creates a new `CFURL` object by resolving the relative portion of a URL against its base.
- [`CFURLCreateAbsoluteURLWithBytes(_:_:_:_:_:_:)`](cfurlcreateabsoluteurlwithbytes(____________)~4936d1.md) — Creates a new `CFURL` object by resolving the relative portion of a URL, specified as bytes, against its given base URL.
- [`CFURLCreateByResolvingBookmarkData(_:_:_:_:_:_:_:)`](cfurlcreatebyresolvingbookmarkdata(______________)~230a78.md) — Returns a new URL made by resolving bookmark data.
- [`CFURLCreateCopyAppendingPathComponent(_:_:_:_:)`](cfurlcreatecopyappendingpathcomponent(________)~43b34b.md) — Creates a copy of a given URL and appends a path component.
- [`CFURLCreateCopyAppendingPathExtension(_:_:_:)`](cfurlcreatecopyappendingpathextension(______)~de85ee.md) — Creates a copy of a given URL and appends a path extension.
- [`CFURLCreateCopyDeletingLastPathComponent(_:_:)`](cfurlcreatecopydeletinglastpathcomponent(____)~9a72b8.md) — Creates a copy of a given URL with the last path component deleted.
- [`CFURLCreateCopyDeletingPathExtension(_:_:)`](cfurlcreatecopydeletingpathextension(____)~1bf998.md) — Creates a copy of a given URL with its last path extension removed.
- [`CFURLCreateFilePathURL(_:_:_:)`](cfurlcreatefilepathurl(______)~5f9fbf.md) — Returns a new file path URL that refers to the same resource as a specified URL.
- [`CFURLCreateFileReferenceURL(_:_:_:)`](cfurlcreatefilereferenceurl(______)~6f5632.md) — Returns a new file reference URL that points to the same resource as a specified URL.
- [`CFURLCreateFromFileSystemRepresentation(_:_:_:_:)`](cfurlcreatefromfilesystemrepresentation(________)~ec71e6.md) — Creates a new `CFURL` object for a file system entity using the native representation.
- [`CFURLCreateFromFileSystemRepresentationRelativeToBase(_:_:_:_:_:)`](cfurlcreatefromfilesystemrepresentationrelativetobase(__________)~bd0dd8.md) — Creates a `CFURL` object from a native character string path relative to a base URL.
- [`CFURLCreateFromFSRef(_:_:)`](cfurlcreatefromfsref(____)~854dc8.md) — Creates a URL from a given directory or file. *(deprecated)*
- [`CFURLCreateWithBytes(_:_:_:_:_:)`](cfurlcreatewithbytes(__________)~9d6ac1.md) — Creates a `CFURL` object using a given character bytes.
- [`CFURLCreateWithFileSystemPath(_:_:_:_:)`](cfurlcreatewithfilesystempath(________)~c5ee51.md) — Creates a `CFURL` object using a local file system path string.
- [`CFURLCreateWithFileSystemPathRelativeToBase(_:_:_:_:_:)`](cfurlcreatewithfilesystempathrelativetobase(__________)~29d64e.md) — Creates a `CFURL` object using a local file system path string relative to a base URL.
- [`CFURLCreateWithString(_:_:_:)`](cfurlcreatewithstring(______)~c66b82.md) — Creates a `CFURL` object using a given `CFString` object.

### Accessing the Parts of a URL

- [`CFURLCanBeDecomposed(_:)`](cfurlcanbedecomposed(__)~b1becf.md) — Determines if the given URL conforms to RFC 1808 and therefore can be decomposed.
- [`CFURLCopyFileSystemPath(_:_:)`](cfurlcopyfilesystempath(____)~530625.md) — Returns the path portion of a given URL.
- [`CFURLCopyFragment(_:_:)`](cfurlcopyfragment(____)~1a6366.md) — Returns the fragment from a given URL.
- [`CFURLCopyHostName(_:)`](cfurlcopyhostname(__)~07be1d.md) — Returns the host name of a given URL.
- [`CFURLCopyLastPathComponent(_:)`](cfurlcopylastpathcomponent(__)~1ae3ed.md) — Returns the last path component of a given URL.
- [`CFURLCopyNetLocation(_:)`](cfurlcopynetlocation(__)~2b5cd9.md) — Returns the net location portion of a given URL.
- [`CFURLCopyParameterString(_:_:)`](cfurlcopyparameterstring(____)~9e31d9.md) — Returns the parameter string from a given URL. *(deprecated)*
- [`CFURLCopyPassword(_:)`](cfurlcopypassword(__)~d52070.md) — Returns the password of a given URL.
- [`CFURLCopyPath(_:)`](cfurlcopypath(__)~1b195a.md) — Returns the path portion of a given URL.
- [`CFURLCopyPathExtension(_:)`](cfurlcopypathextension(__)~6daeb1.md) — Returns the path extension of a given URL.
- [`CFURLCopyQueryString(_:_:)`](cfurlcopyquerystring(____)~3a3737.md) — Returns the query string of a given URL.
- [`CFURLCopyResourceSpecifier(_:)`](cfurlcopyresourcespecifier(__)~d517ec.md) — Returns any additional resource specifiers after the path.
- [`CFURLCopyScheme(_:)`](cfurlcopyscheme(__)~7b9e2f.md) — Returns the scheme portion of a given URL.
- [`CFURLCopyStrictPath(_:_:)`](cfurlcopystrictpath(____)~97f796.md) — Returns the path portion of a given URL.
- [`CFURLCopyUserName(_:)`](cfurlcopyusername(__)~61d27d.md) — Returns the user name from a given URL.
- [`CFURLGetPortNumber(_:)`](cfurlgetportnumber(__)~bd0a1e.md) — Returns the port number from a given URL.
- [`CFURLHasDirectoryPath(_:)`](cfurlhasdirectorypath(__)~283371.md) — Determines if a given URL’s path represents a directory.

### Converting URLs to Other Representations

- [`CFURLCreateData(_:_:_:_:)`](cfurlcreatedata(________)~1b6ac8.md) — Creates a `CFData` object containing the content of a given URL.
- [`CFURLCreateStringByAddingPercentEscapes(_:_:_:_:_:)`](cfurlcreatestringbyaddingpercentescapes(__________)~1a2790.md) — Creates a copy of a string, replacing certain characters with the equivalent percent escape sequence based on the specified encoding. *(deprecated)*
- [`CFURLCreateStringByReplacingPercentEscapes(_:_:_:)`](cfurlcreatestringbyreplacingpercentescapes(______)~eb59ff.md) — Creates a new string by replacing any percent escape sequences with their character equivalent.
- [`CFURLCreateStringByReplacingPercentEscapesUsingEncoding(_:_:_:_:)`](cfurlcreatestringbyreplacingpercentescapesusingencoding(________)~5530c0.md) — Creates a new string by replacing any percent escape sequences with their character equivalent. *(deprecated)*
- [`CFURLGetFileSystemRepresentation(_:_:_:_:)`](cfurlgetfilesystemrepresentation(________)~0b7e39.md) — Fills a buffer with the file system’s native string representation of a given URL’s path.
- [`CFURLGetFSRef(_:_:)`](cfurlgetfsref(____)~bc9151.md) — Converts a given URL to a file or directory object. *(deprecated)*
- [`CFURLGetString(_:)`](cfurlgetstring(__)~c677d2.md) — Returns the URL as a `CFString` object.

### Getting URL Properties

- [`CFURLGetBaseURL(_:)`](cfurlgetbaseurl(__)~f57e30.md) — Returns the base URL of a given URL if it exists.
- [`CFURLGetBytes(_:_:_:)`](cfurlgetbytes(______)~d56dc4.md) — Returns by reference the byte representation of a URL object.
- [`CFURLGetByteRangeForComponent(_:_:_:)`](cfurlgetbyterangeforcomponent(______)~3f9b82.md) — Returns the range of the specified component in the bytes of a URL.
- [`CFURLGetTypeID()`](cfurlgettypeid().md) — Returns the type identifier for the `CFURL` opaque type.
- [`CFURLResourceIsReachable(_:_:)`](cfurlresourceisreachable(____)~6491e0.md) — Returns whether the resource pointed to by a file URL can be reached.

### Getting and Setting File System Resource Properties

- [`CFURLClearResourcePropertyCache(_:)`](cfurlclearresourcepropertycache(__)~af995f.md) — Removes all cached resource values and temporary resource values from the URL object.
- [`CFURLClearResourcePropertyCacheForKey(_:_:)`](cfurlclearresourcepropertycacheforkey(____)~3ce9dc.md) — Removes the cached resource value identified by a given key from the URL object.
- [`CFURLCopyResourcePropertiesForKeys(_:_:_:)`](cfurlcopyresourcepropertiesforkeys(______)~22ccce.md) — Returns the resource values for the properties identified by specified array of keys.
- [`CFURLCopyResourcePropertyForKey(_:_:_:_:)`](cfurlcopyresourcepropertyforkey(________)~85fad0.md) — Returns the value of a given resource property of a given URL.
- [`CFURLCreateResourcePropertiesForKeysFromBookmarkData(_:_:_:)`](cfurlcreateresourcepropertiesforkeysfrombookmarkdata(______)~6d1834.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`CFURLCreateResourcePropertyForKeyFromBookmarkData(_:_:_:)`](cfurlcreateresourcepropertyforkeyfrombookmarkdata(______)~e4b178.md) — Returns the value of a resource property from specified bookmark data.
- [`CFURLSetResourcePropertiesForKeys(_:_:_:)`](cfurlsetresourcepropertiesforkeys(______)~c5544f.md) — Sets the URL’s resource properties for a given set of keys to a given set of values.
- [`CFURLSetResourcePropertyForKey(_:_:_:_:)`](cfurlsetresourcepropertyforkey(________)~6e0bf8.md) — Sets the URL’s resource property for a given key to a given value.
- [`CFURLSetTemporaryResourcePropertyForKey(_:_:_:)`](cfurlsettemporaryresourcepropertyforkey(______)~96f13b.md) — Sets a temporary resource value on the URL.

### Working with Bookmark Data

- [`CFURLCreateBookmarkData(_:_:_:_:_:_:)`](cfurlcreatebookmarkdata(____________)~31bd06.md) — Returns bookmark data for a URL, created with specified options and resource values.
- [`CFURLCreateBookmarkDataFromAliasRecord(_:_:)`](cfurlcreatebookmarkdatafromaliasrecord(____)~5824ae.md) — Initializes and returns bookmark data derived from an alias record. *(deprecated)*
- [`CFURLCreateBookmarkDataFromFile(_:_:_:)`](cfurlcreatebookmarkdatafromfile(______)~4edbde.md) — Initializes and returns bookmark data derived from a file pointed to by a specified URL.
- [`CFURLWriteBookmarkDataToFile(_:_:_:_:)`](cfurlwritebookmarkdatatofile(________)~4752e3.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`CFURLStartAccessingSecurityScopedResource(_:)`](cfurlstartaccessingsecurityscopedresource(__)~b08613.md) — In an app that has adopted App Sandbox, makes the resource pointed to by a security-scoped URL available to the app.
- [`CFURLStopAccessingSecurityScopedResource(_:)`](cfurlstopaccessingsecurityscopedresource(__)~dc130d.md) — In an app that adopts App Sandbox, revokes access to the resource pointed to by a security-scoped URL.

### Bookmark Data Types

- [`CFURLBookmarkCreationOptions`](cfurlbookmarkcreationoptions.md) — Type for bookmark data creation options.
- [`CFURLBookmarkFileCreationOptions`](cfurlbookmarkfilecreationoptions.md) — Type for bookmark file creation options.
- [`CFURLBookmarkResolutionOptions`](cfurlbookmarkresolutionoptions.md) — Type for bookmark data resolution options.

### Bookmark Data Constants

- [Bookmark Data Creation Options](bookmark-data-creation-options.md) — Options used when creating bookmark data.
- [Bookmark Data Resolution Options](bookmark-data-resolution-options.md) — Options used when resolving bookmark data.

### File System Constants

- [Common File System Resource Keys](common-file-system-resource-keys.md) — Keys that are applicable to file system URLs.
- [File Resource Types](file-resource-types.md) — Possible values for the [`kCFURLFileResourceTypeKey`](kcfurlfileresourcetypekey.md) key.
- [File Property Keys](file-property-keys.md) — Keys that apply to properties of files.
- [iCloud Constants](icloud-constants.md) — These constants can be used to determining whether a file is stored in the cloud and to obtain information about its status.
- [Volume Property Keys](volume-property-keys.md) — Keys that apply to volumes.
- [CFError userInfo Dictionary Keys](cferror-userinfo-dictionary-keys.md) — Keys in the userInfo dictionary of a `CFError` object when certain CFURL functions return an error.

### Miscellaneous

- [`CFURLComponentType`](cfurlcomponenttype.md) — The types of components in a URL.
- [`CFURLPathStyle`](cfurlpathstyle.md) — Options you can use to determine how CFURL functions parse a file system path name.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
- [`CFAttributedString`](cfattributedstring.md)
- [`CFBag`](cfbag.md)
- [`CFBinaryHeap`](cfbinaryheap.md)
- [`CFBitVector`](cfbitvector.md)
- [`CFBoolean`](cfboolean.md)
- [`CFBundle`](cfbundle.md)
- [`CFCalendar`](cfcalendar.md)
- [`CFCharacterSet`](cfcharacterset.md)
- [`CFData`](cfdata.md)
- [`CFDate`](cfdate.md)
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
