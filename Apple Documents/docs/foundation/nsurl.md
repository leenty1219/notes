---
title: "NSURL"
path: /documentation/foundation/nsurl
url: https://developer.apple.com/documentation/foundation/nsurl
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURL

*Class*

An object that represents the location of a resource, such as an item on a remote server or the path to a local file.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSURL
```

## Mentioned in

- [Implementing Handoff in Your App](implementing-handoff-in-your-app.md)

## Overview

In Swift, this object bridges to [`URL`](url.md); use [`NSURL`](nsurl.md) when you need reference semantics or other Foundation-specific behavior.

You can use URL objects to construct URLs and access their parts. For URLs that represent local files, you can also manipulate properties of those files directly, such as changing the file’s last modification date. Finally, you can pass URL objects to other APIs to retrieve the contents of those URLs. For example, you can use the [`URLSession`](urlsession.md), [`NSURLConnection`](nsurlconnection.md), and [`NSURLDownload`](nsurldownload.md) classes to access the contents of remote resources, as described in [URL Loading System](url-loading-system.md).

URL objects are the preferred way to refer to local files. Most objects that read data from or write data to a file have methods that accept an [`NSURL`](nsurl.md) object instead of a pathname as the file reference. For example, you can get the contents of a local file URL as an `NSString` object using the `NSString/init(contentsOfURL:encoding:)-715fw` initializer, or as an `NSData` object using the `NSData/init(contentsOfURL:options:)-5abi3` initializer.

You can also use URLs for interapplication communication. In macOS, the [`NSWorkspace`](../appkit/nsworkspace.md) class provides the [`open(_:)`](../appkit/nsworkspace/open(__)~0a9108.md) method to open a location specified by a URL. Similarly, in iOS, the [`UIApplication`](../uikit/uiapplication.md) class provides the [`open(_:options:completionHandler:)`](../uikit/uiapplication/open(__options_completionhandler_)~873b3b.md) method.

Additionally, you can use URLs when working with pasteboards, as described in NSURL Additions Reference (part of the AppKit framework).

The [`NSURL`](nsurl.md) class is “toll-free bridged” with its Core Foundation counterpart, [`CFURL`](../corefoundation/cfurl.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information on toll-free bridging.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`URL`](url.md) structure, which bridges to the [`NSURL`](nsurl.md) class. For more information about value types, see [Classes and Structures](https://developer.apple.com/library/archive/documentation/Swift/Conceptual/Swift_Programming_Language/ClassesAndStructures.html#//apple_ref/doc/uid/TP40014097-CH13) in [The Swift Programming Language (Swift 4.1)](https://developer.apple.com/library/archive/documentation/Swift/Conceptual/Swift_Programming_Language/index.html#//apple_ref/doc/uid/TP40014097) and [Working with Cocoa Frameworks](https://developer.apple.com/library/archive/documentation/Swift/Conceptual/BuildingCocoaApps/WorkingWithCocoaDataTypes.html#//apple_ref/doc/uid/TP40014216-CH6) in [Using Swift with Cocoa and Objective-C (Swift 4.1)](https://developer.apple.com/library/archive/documentation/Swift/Conceptual/BuildingCocoaApps/index.html#//apple_ref/doc/uid/TP40014216).

### Structure of a URL

An [`NSURL`](nsurl.md) object is composed of two parts—a potentially `nil` base URL and a string that is resolved relative to the base URL. An [`NSURL`](nsurl.md) object is considered absolute if its string part is fully resolved without a base; all other URLs are considered relative.

For example, when constructing an `NSURL` object, you might specify `file:///path/to/user/` as the base URL and `folder/file.html` as the string part, as follows:

```objc
NSURL *baseURL = [NSURL fileURLWithPath:@"file:///path/to/user/"];
NSURL *URL = [NSURL URLWithString:@"folder/file.html" relativeToURL:baseURL];
NSLog(@"absoluteURL = %@", [URL absoluteURL]);
```

When fully resolved, the absolute URL is `file:///path/to/user/folder/file.html`.

A URL can be also be divided into pieces based on its structure. For example, the URL `https://johnny:p4ssw0rd@www.example.com:443/script.ext;param=value?query=value#ref` contains the following URL components:

| Component | Value |
|---|---|
| [`scheme`](nsurl/scheme.md) | `https` |
| [`user`](nsurl/user.md) | `johnny` |
| [`password`](nsurl/password.md) | `p4ssw0rd` |
| [`host`](nsurl/host.md) | `www.example.com` |
| [`port`](nsurl/port.md) | `443` |
| [`path`](nsurl/path.md) | `/script.ext` |
| [`pathExtension`](nsurl/pathextension.md) | `ext` |
| [`pathComponents`](nsurl/pathcomponents.md) | `["/", "script.ext"]` |
| [`parameterString`](nsurl/parameterstring.md) | `param=value` |
| [`query`](nsurl/query.md) | `query=value` |
| [`fragment`](nsurl/fragment.md) | `ref` |

The [`NSURL`](nsurl.md) class provides properties that let you examine each of these components.

> **Important**
>
>  For apps linked on or after iOS 17 and aligned OS versions, [`NSURL`](nsurl.md) parsing has updated from the obsolete RFC 1738/1808 parsing to the same [RFC 3986](https://www.ietf.org/rfc/rfc3986.txt) parsing as [`NSURLComponents`](nsurlcomponents.md). This unifies the parsing behaviors of the `NSURL` and `NSURLComponents` APIs. Now, `NSURL` automatically percent- and IDNA-encodes invalid characters to help create a valid URL.
>
> To check if a `URLString` is strictly valid according to the RFC, use the new `[NSURL URLWithString:URLString encodingInvalidCharacters:NO]` method. This method leaves all characters as they are and returns `nil` if `URLString` is explicitly invalid.

For apps linked before iOS 17, the [`NSURL`](nsurl.md) class parses URLs according to [RFC 1808](https://tools.ietf.org/html/rfc1808), [RFC 1738](https://tools.ietf.org/html/rfc1738), and [RFC 2732](https://tools.ietf.org/html/rfc2732).

### Bookmarks and Security Scope

Starting with OS X v10.6 and iOS 4.0, the [`NSURL`](nsurl.md) class provides a facility for creating and using bookmark objects. A **bookmark** provides a persistent reference to a file-system resource. When you resolve a bookmark, you obtain a URL to the resource’s current location. A bookmark’s association with a file-system resource (typically a file or folder) usually continues to work if the user moves or renames the resource, or if the user relaunches your app or restarts the system.

For a general introduction to using bookmarks, read [Locating Files Using Bookmarks](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/AccessingFilesandDirectories/AccessingFilesandDirectories.html#//apple_ref/doc/uid/TP40010672-CH3-SW10) in [File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40010672).

In a macOS app that adopts App Sandbox, you can use **security-scoped bookmarks** to gain access to file-system resources outside your app’s sandbox. These bookmarks preserve the user’s intent to give your app access to a resource across app launches. For details on how this works, including information on the entitlements you need in your Xcode project, read [Security-Scoped Bookmarks and Persistent Resource Access](https://developer.apple.com/library/archive/documentation/Security/Conceptual/AppSandboxDesignGuide/AppSandboxInDepth/AppSandboxInDepth.html#//apple_ref/doc/uid/TP40011183-CH3-SW16) in [App Sandbox Design Guide](https://developer.apple.com/library/archive/documentation/Security/Conceptual/AppSandboxDesignGuide/AboutAppSandbox/AboutAppSandbox.html#//apple_ref/doc/uid/TP40011183). The methods for using security-scoped bookmarks are described in this document in Working with Bookmark Data.

When you resolve a security-scoped bookmark, you get a security-scoped URL.

### Security-Scoped URLs

Security-scoped URLs provide access to resources outside an app’s sandbox. In macOS, you get access to security-scoped URLs when you resolve a security-scoped bookmark. In iOS, apps that *open* or *move* documents using a [`UIDocumentPickerViewController`](../uikit/uidocumentpickerviewcontroller.md) also receive security-scoped URLs.

To gain access to a security-scoped URL, you must call the [`startAccessingSecurityScopedResource()`](nsurl/startaccessingsecurityscopedresource().md) method (or its Core Foundation equivalent, the [`CFURLStartAccessingSecurityScopedResource(_:)`](../corefoundation/cfurlstartaccessingsecurityscopedresource(__)~b08613.md) function). For iOS apps, if you use a [`UIDocument`](../uikit/uidocument.md) to access the URL, it automatically manages the security-scoped URL for you.

If `startAccessingSecurityScopedResource` (or `CFUrLStartAccessingSecurityScopedResource`) returns [`true`](../swift/true.md), you must relinquish your access by calling the [`stopAccessingSecurityScopedResource()`](nsurl/stopaccessingsecurityscopedresource().md) method (or its Core Foundation equivalent, the [`CFURLStopAccessingSecurityScopedResource(_:)`](../corefoundation/cfurlstopaccessingsecurityscopedresource(__)~dc130d.md) function). You should relinquish your access as soon as you have finished using the file. After you call these methods, you immediately lose access to the resource in question.

> **Warning**
>
>  If you fail to relinquish your access when you no longer need a file-system resource, your app leaks kernel resources. If sufficient kernel resources are leaked, your app loses its ability to add file-system locations to its sandbox, using Powerbox, security-scoped bookmarks, or similar APIs, until relaunched.

#### Security-Scoped URLs and String Paths

In a macOS app, when you copy a security-scoped URL, the copy has the security scope of the original. You gain access to the file-system resource (that the URL points to) just as you would with the original URL: by calling the [`startAccessingSecurityScopedResource()`](nsurl/startaccessingsecurityscopedresource().md) method (or its Core Foundation equivalent).

If you need a security-scoped URL’s path as a string value (as provided by the [`path`](nsurl/path.md) method), such as to provide to an API that requires a string value, obtain the path from the URL as needed. Note, however, that a string-based path obtained from a security-scoped URL *does not* have security scope and you cannot use that string to obtain access to a security-scoped resource.

### iCloud Document Thumbnails

With OS X v10.10 and iOS 8.0, the NSURL class includes the ability to get and set document thumbnails as a resource property for iCloud documents. You can get a dictionary of [`NSImage`](../appkit/nsimage.md) objects in macOS or [`UIImage`](../uikit/uiimage.md) objects in iOS using the [`getResourceValue(_:forKey:)`](nsurl/getresourcevalue(__forkey_)~a91fc1.md) or [`getPromisedItemResourceValue(_:forKey:)`](nsurl/getpromiseditemresourcevalue(__forkey_)~871fb3.md) methods.

**Swift**

```swift
let URL = self.URLForDocument()
var thumbnails: AnyObject?
 
do {
    try URL.getResourceValue(&thumbnails, forKey: NSURLThumbnailDictionaryKey)
    if let thumbnails = thumbnails as? [NSString: NSImage] {
        let image = thumbnails[NSThumbnail1024x1024SizeKey]
    }
} catch {
    // handle the error
}
```

**Objective-C**

```objc
NSURL *URL = [self URLForDocument];
NSDictionary *thumbnails = nil;
NSError *error = nil;
 
BOOL success = [URL getPromisedItemResourceValue:&thumbnails
                                          forKey:NSURLThumbnailDictionaryKey
                                           error:&error];
if (success) {
  NSImage *image = thumbnails[NSThumbnail1024x1024SizeKey];
} else {
  // handle the error
}
```

In macOS, you can set a dictionary of thumbnails using the [`setResourceValue(_:forKey:)`](nsurl/setresourcevalue(__forkey_)~865dfd.md) method. You can also get or set all the thumbnails as an `NSImage` object with multiple representations by using the [`thumbnailKey`](urlresourcekey/thumbnailkey.md).

**Swift**

```swift
let URL = self.URLForDocument()
let thumbnail = self.createDocumentThumbnail()
 
do {
    try URL.setResourceValue([NSThumbnail1024x1024SizeKey: thumbnail], forKey: NSURLThumbnailDictionaryKey)
} catch {
    // handle the error
}
```

**Objective-C**

```objc
NSURL *URL = [self URLForDocument];
NSImage *thumbnail = [self createDocumentThumbnail];
NSError *error = nil;
 
BOOL success = [URL setResourceValue:@{NSThumbnail1024x1024SizeKey : thumbnail}
                              forKey:NSURLThumbnailDictionaryKey
                               error:&error];
 
if (!success) {
  // handle the error
}
```

> **Note**
>
>  Do not set the [`thumbnailDictionaryKey`](urlresourcekey/thumbnaildictionarykey.md) key directly. Modifying this key interferes with document tracking and can create duplicates of your document, as well as other possible problems.
>
> In iOS, use a [`UIDocument`](../uikit/uidocument.md) subclass to manage your file. Set the thumbnail by overriding the document’s [`fileAttributesToWrite(to:for:)`](../uikit/uidocument/fileattributestowrite(to_for_)~ccf11f.md) method and returning a dictionary that contains the proper thumbnail keys (along with any other file attributes).
>
> In macOS, follow the instructions for creating thumbnails given in [Quick Look Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/Quicklook_Programming_Guide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40005020).

> **Note**
>
>  Although the thumbnail API is designed to support multiple image resolutions, currently it only supports 1024 x 1024 pixel thumbnails.

## Topics

### Creating a URL object

- [`init(string:)`](nsurl/init(string_)~61b880.md) — Initializes an NSURL object with a provided URL string.
- [`init(string:encodingInvalidCharacters:)`](nsurl/init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates an instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(string:relativeTo:)`](nsurl/init(string_relativeto_)~93cfde.md) — Initializes an NSURL object with a base URL and a relative string.
- [`fileURL(withPath:isDirectory:)`](nsurl/fileurl(withpath_isdirectory_)~66d88c.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:isDirectory:)`](nsurl/init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`fileURL(withPath:relativeTo:)`](nsurl/fileurl(withpath_relativeto_)~f9a848.md) — Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`init(fileURLWithPath:relativeTo:)`](nsurl/init(fileurlwithpath_relativeto_)~74eef8.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:isDirectory:relativeTo:)`](nsurl/fileurl(withpath_isdirectory_relativeto_)~931e12.md) — Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`init(fileURLWithPath:isDirectory:relativeTo:)`](nsurl/init(fileurlwithpath_isdirectory_relativeto_)~d46a95.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:)`](nsurl/fileurl(withpath_)~e69fcf.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:)`](nsurl/init(fileurlwithpath_)~f08a56.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`fileURL(withPathComponents:)`](nsurl/fileurl(withpathcomponents_)~f48d54.md) — Initializes and returns a newly created NSURL object as a file URL with specified path components.
- [`init(resolvingAliasFileAt:options:)`](nsurl/init(resolvingaliasfileat_options_)~e98dab.md) — Returns a new URL made by resolving the alias file at `url`.
- [`init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)`](nsurl/init(resolvingbookmarkdata_options_relativeto_bookmarkdataisstale_)~01fde5.md) — Initializes a newly created NSURL that points to a location specified by resolving bookmark data.
- [`fileURL(withFileSystemRepresentation:isDirectory:relativeTo:)`](nsurl/fileurl(withfilesystemrepresentation_isdirectory_relativeto_)~5d9d1b.md) — Returns a new URL object initialized with a C string representing a local file system path.
- [`getFileSystemRepresentation(_:maxLength:)`](nsurl/getfilesystemrepresentation(__maxlength_)~d7197a.md) — Fills the provided buffer with a C string representing a local file system path.
- [`init(fileURLWithFileSystemRepresentation:isDirectory:relativeTo:)`](nsurl/init(fileurlwithfilesystemrepresentation_isdirectory_relativeto_)~0ba9ce.md) — Initializes a URL object with a C string representing a local file system path.
- [`absoluteURL(withDataRepresentation:relativeTo:)`](nsurl/absoluteurl(withdatarepresentation_relativeto_)~49211d.md) — Initializes and returns a newly created absolute NSURL using the contents of the given data, relative to a base URL.
- [`init(absoluteURLWithDataRepresentation:relativeTo:)`](nsurl/init(absoluteurlwithdatarepresentation_relativeto_)~d422d1.md) — Initializes a newly created absolute NSURL using the contents of the given data, relative to a base URL.
- [`init(dataRepresentation:relativeTo:)`](nsurl/init(datarepresentation_relativeto_)~be098d.md) — Initializes a newly created NSURL using the contents of the given data, relative to a base URL.
- [`dataRepresentation`](nsurl/datarepresentation.md) — The data representation of the URL’s relativeString.

### Querying an NSURL

- [`checkResourceIsReachableAndReturnError(_:)`](nsurl/checkresourceisreachableandreturnerror(__)~7c31cd.md) — Returns whether the resource pointed to by a file URL can be reached.
- [`isFileReferenceURL()`](nsurl/isfilereferenceurl().md) — Returns whether the URL is a file reference URL.
- [`isFileURL`](nsurl/isfileurl.md) — A boolean value that determines whether the receiver is a file URL.

### Accessing the Parts of the URL

- [`absoluteString`](nsurl/absolutestring.md) — The URL string for the receiver as an absolute URL. (read-only)
- [`absoluteURL`](nsurl/absoluteurl.md) — An absolute URL that refers to the same resource as the receiver. (read-only)
- [`baseURL`](nsurl/baseurl.md) — The base URL. (read-only)
- [`fileSystemRepresentation`](nsurl/filesystemrepresentation.md) — A C string containing the URL’s file system path. (read-only)
- [`fragment`](nsurl/fragment.md) — The fragment identifier, conforming to RFC 1808. (read-only)
- [`host`](nsurl/host.md) — The host, conforming to RFC 1808. (read-only)
- [`lastPathComponent`](nsurl/lastpathcomponent.md) — The last path component. (read-only)
- [`parameterString`](nsurl/parameterstring.md) — The parameter string conforming to RFC 1808. (read-only) *(deprecated)*
- [`password`](nsurl/password.md) — The password conforming to RFC 1808. (read-only)
- [`path`](nsurl/path.md) — The path, conforming to RFC 1808. (read-only)
- [`pathComponents`](nsurl/pathcomponents.md) — An array containing the  path components. (read-only)
- [`pathExtension`](nsurl/pathextension.md) — The path extension. (read-only)
- [`port`](nsurl/port.md) — The port, conforming to RFC 1808.
- [`query`](nsurl/query.md) — The query string, conforming to RFC 1808.
- [`relativePath`](nsurl/relativepath.md) — The relative path, conforming to RFC 1808. (read-only)
- [`relativeString`](nsurl/relativestring.md) — A string representation of the relative portion of the URL. (read-only)
- [`resourceSpecifier`](nsurl/resourcespecifier.md) — The resource specifier. (read-only)
- [`scheme`](nsurl/scheme.md) — The scheme. (read-only)
- [`standardized`](nsurl/standardized.md) — A copy of the URL with any instances of `".."` or `"."` removed from its path. (read-only)
- [`user`](nsurl/user.md) — The user name, conforming to RFC 1808.

### Accessing Resource Values

- [`resourceValues(forKeys:)`](nsurl/resourcevalues(forkeys_)~816584.md) — Returns the resource values for the properties identified by specified array of keys.
- [`getResourceValue(_:forKey:)`](nsurl/getresourcevalue(__forkey_)~a91fc1.md) — Returns the value of the resource property for the specified key.
- [`setResourceValue(_:forKey:)`](nsurl/setresourcevalue(__forkey_)~865dfd.md) — Sets the URL’s resource property for a given key to a given value.
- [`setResourceValues(_:)`](nsurl/setresourcevalues(__)~c85199.md) — Sets the URL’s resource properties for a given set of keys to a given set of values.
- [`removeAllCachedResourceValues()`](nsurl/removeallcachedresourcevalues().md) — Removes all cached resource values and temporary resource values from the URL object.
- [`removeCachedResourceValue(forKey:)`](nsurl/removecachedresourcevalue(forkey_)~ee9db7.md) — Removes the cached resource value identified by a given key from the URL object.
- [`setTemporaryResourceValue(_:forKey:)`](nsurl/settemporaryresourcevalue(__forkey_)~aa5371.md) — Sets a temporary resource value on the URL object.
- [`URLResourceKey`](urlresourcekey.md) — Keys that apply to file system URLs.

### Modifying and Converting a File URL

- [`filePathURL`](nsurl/filepathurl.md) — A file path URL that points to the same resource as the URL object. (read-only)
- [`fileReferenceURL()`](nsurl/filereferenceurl().md) — Returns a new file reference URL that points to the same resource as the receiver.
- [`appendingPathComponent(_:)`](nsurl/appendingpathcomponent(__)~5c3c5e.md) — Returns a new URL by appending a path component to the original URL.
- [`appendingPathComponent(_:isDirectory:)`](nsurl/appendingpathcomponent(__isdirectory_)~931b3e.md) — Returns a new URL by appending a path component to the original URL, along with a trailing slash if the component is a directory.
- [`appendingPathComponent(_:conformingTo:)`](nsurl/appendingpathcomponent(__conformingto_)~2a0848.md) — Returns a URL by appending the specified path component with the file extension for a uniform type identifier.
- [`appendingPathExtension(_:)`](nsurl/appendingpathextension(__)~b0cea5.md) — Returns a new URL by appending a path extension to the original URL.
- [`appendingPathExtension(for:)`](nsurl/appendingpathextension(for_)~a441a7.md) — Returns a URL by appending the path extension for a uniform type identifier.
- [`deletingLastPathComponent`](nsurl/deletinglastpathcomponent.md) — A URL you create by removing the last path component from the receiver. (read-only)
- [`deletingPathExtension`](nsurl/deletingpathextension.md) — A URL you create by removing the path extension from the receiver, if any. (read-only)
- [`resolvingSymlinksInPath`](nsurl/resolvingsymlinksinpath.md) — A URL that points to the same resource as the receiver and includes no symbolic links. (read-only)
- [`standardizingPath`](nsurl/standardizingpath.md) — A URL that points to the same resource as the original URL using an absolute path. (read-only)
- [`hasDirectoryPath`](nsurl/hasdirectorypath.md) — A Boolean value that indicates whether the URL string’s path represents a directory.

### Working with Bookmark Data

- [`bookmarkData(withContentsOf:)`](nsurl/bookmarkdata(withcontentsof_)~9b604e.md) — Initializes and returns bookmark data derived from an alias file pointed to by a specified URL.
- [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](nsurl/bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) — Returns a bookmark for the URL, created with specified options and resource values.
- [`resourceValues(forKeys:fromBookmarkData:)`](nsurl/resourcevalues(forkeys_frombookmarkdata_)~605790.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`writeBookmarkData(_:to:options:)`](nsurl/writebookmarkdata(__to_options_)~c8e319.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`startAccessingSecurityScopedResource()`](nsurl/startaccessingsecurityscopedresource().md) — In an app that has adopted App Sandbox, makes the resource pointed to by a security-scoped URL available to the app.
- [`stopAccessingSecurityScopedResource()`](nsurl/stopaccessingsecurityscopedresource().md) — In an app that adopts App Sandbox, revokes access to the resource pointed to by a security-scoped URL.
- [`NSURL.BookmarkFileCreationOptions`](nsurl/bookmarkfilecreationoptions.md) — Options used when creating file bookmark data
- [`NSURL.BookmarkCreationOptions`](nsurl/bookmarkcreationoptions.md) — Options used when creating bookmark data.
- [`NSURL.BookmarkResolutionOptions`](nsurl/bookmarkresolutionoptions.md) — Options used when resolving bookmark data.

### Working with Promised Items

- [`checkPromisedItemIsReachableAndReturnError(_:)`](nsurl/checkpromiseditemisreachableandreturnerror(__)~f3dd8e.md) — Returns whether the promised item can be reached.
- [`getPromisedItemResourceValue(_:forKey:)`](nsurl/getpromiseditemresourcevalue(__forkey_)~871fb3.md) — Returns the value of the resource property for the specified key.
- [`promisedItemResourceValues(forKeys:)`](nsurl/promiseditemresourcevalues(forkeys_)~43aeb7.md) — Returns the resource values for the properties identified by specified array of keys.

### Working with Pasteboards

- [`init(fromPasteboard:)`](nsurl/init(frompasteboard_)~f433d0.md) — Reads an NSURL object off of the specified pasteboard.
- [`write(to:)`](nsurl/write(to_)~d457d8.md) — Writes the URL to the specified pasteboard.

### Using Quick Looks

- [`customPlaygroundQuickLook`](nsurl/customplaygroundquicklook.md) — A custom playground Quick Look for this instance. *(deprecated)*

### Constants

- [NSURL Schemes](nsurl-schemes.md) — The schemes that the `NSURL` class is able to parse.
- [NSError userInfo Dictionary Keys](nserror-userinfo-dictionary-keys.md) — Keys in the userInfo dictionary of an `NSError` object when certain NSURL methods return an error.

### Deprecated

- [`init(scheme:host:path:)`](nsurl/init(scheme_host_path_)~a61e9d.md) — Initializes a newly created NSURL with a specified scheme, host, and path. *(deprecated)*

### Initializers

- [`init(absoluteURLWithDataRepresentation:relativeToURL:)`](nsurl/init(absoluteurlwithdatarepresentation_relativetourl_)~0bd521.md)
- [`init(byResolvingAliasFileAtURL:options:)`](nsurl/init(byresolvingaliasfileaturl_options_)~42b00c.md)
- [`init(byResolvingBookmarkData:options:relativeToURL:bookmarkDataIsStale:)`](nsurl/init(byresolvingbookmarkdata_options_relativetourl_bookmarkdataisstale_)~c14acb.md)
- [`init(coder:)`](nsurl/init(coder_)~4dd5ba.md)
- [`init(dataRepresentation:relativeToURL:)`](nsurl/init(datarepresentation_relativetourl_)-8fa9z~4b70b0.md)
- [`init(dataRepresentation:relativeToURL:)`](nsurl/init(datarepresentation_relativetourl_)-8jv1p~c1ffde.md)
- [`init(fileURLWithFileSystemRepresentation:isDirectory:relativeToURL:)`](nsurl/init(fileurlwithfilesystemrepresentation_isdirectory_relativetourl_)~250e2f.md)
- [`init(fileURLWithPath:isDirectory:relativeToURL:)`](nsurl/init(fileurlwithpath_isdirectory_relativetourl_)~cec496.md)
- [`init(fileURLWithPath:relativeToURL:)`](nsurl/init(fileurlwithpath_relativetourl_)~139b09.md)
- [`init(pasteboardPropertyList:ofType:)`](nsurl/init(pasteboardpropertylist_oftype_)~2088ef.md)
- [`init(string:relativeToURL:)`](nsurl/init(string_relativetourl_)-48a3i~fcb623.md)
- [`init(string:relativeToURL:)`](nsurl/init(string_relativetourl_)-6beup~37b646.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSItemProviderReading`](nsitemproviderreading.md) — The protocol for implementing a class to allow an item provider to create an instance of the class.
- [`NSItemProviderWriting`](nsitemproviderwriting.md) — The protocol for implementing a class to allow an item provider to retrieve data from an instance of the class.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSPasteboardReading`](../appkit/nspasteboardreading.md) — A set of methods that defines the interface for initializing an object from a pasteboard.
- [`NSPasteboardWriting`](../appkit/nspasteboardwriting.md) — A set of methods that defines the interface for retrieving a representation of an object that can be written to a pasteboard.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`QLPreviewItem`](../quicklook/qlpreviewitem.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
