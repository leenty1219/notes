---
title: "URL"
path: /documentation/foundation/url
url: https://developer.apple.com/documentation/foundation/url
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URL

*Structure*

A value that identifies the location of a resource, such as an item on a remote server or the path to a local file.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct URL
```

## Mentioned in

- [Using the file system effectively](using-the-file-system-effectively.md)
- [Checking Volume Storage Capacity](checking-volume-storage-capacity.md)
- [Downloading files from websites](downloading-files-from-websites.md)
- [Encoding and Decoding Custom Types](encoding-and-decoding-custom-types.md)
- [Processing URL session data task results with Combine](processing-url-session-data-task-results-with-combine.md)

## Overview

You can construct URLs and access their parts. For URLs that represent local files, you can also manipulate properties of those files directly, such as changing the file’s last modification date. Finally, you can pass URLs to other APIs to retrieve the contents of those URLs. For example, you can use [`URLSession`](urlsession.md) and its related classes to access the contents of remote resources.

URLs are the preferred way to refer to local files. Most objects that read data from or write data to a file have methods that accept a URL instead of a pathname as the file reference. For example, you can get the contents of a local file URL as [`String`](../swift/string.md) by calling [`init(contentsOf:encoding:)`](../swift/string/init(contentsof_encoding_)~289301.md), or as a [`Data`](data.md) by calling [`init(contentsOf:options:)`](data/init(contentsof_options_)~d45eaa.md).

As a convenience, you can use Swift’s `async`-`await` syntax to asynchronously access the contents of a [`URL`](url.md) through the [`resourceBytes`](url/resourcebytes.md) and [`lines`](url/lines.md) properties. These properties use the shared [`URLSession`](urlsession.md) instance to load the resource.

`URL` defines a set of properties for common directories like [`documentsDirectory`](url/documentsdirectory.md) and [`cachesDirectory`](url/cachesdirectory.md), some of which have distinct behaviors for backup or automatic purging. To make the best use of these directories, see [Using the file system effectively](using-the-file-system-effectively.md).

## Topics

### Creating a URL from a string

- [`init(string:)`](url/init(string_)~61b880.md) — Creates a URL instance from the provided string.
- [`init(string:encodingInvalidCharacters:)`](url/init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates a URL instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(string:relativeTo:)`](url/init(string_relativeto_)~93cfde.md) — Creates a URL instance from the provided string, relative to another URL.
- [`init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)`](url/init(resolvingbookmarkdata_options_relativeto_bookmarkdataisstale_)-3ic6f~8c4d08.md) — Creates a URL that refers to a location specified by resolving bookmark data.
- [`init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)`](url/init(resolvingbookmarkdata_options_relativeto_bookmarkdataisstale_)-97e6x~3fb060.md) — Initializes a URL that refers to a location specified by resolving bookmark data.

### Creating a file URL from a string path

- [`init(filePath:directoryHint:relativeTo:)`](url/init(filepath_directoryhint_relativeto_)~d6be7b.md) — Creates a file URL that references a path you specify as a string.
- [`URL.DirectoryHint`](url/directoryhint.md) — A hint to URL file APIs for handling paths that may reference directories.
- [`init(fileURLWithPath:)`](url/init(fileurlwithpath_)~f08a56.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:isDirectory:)`](url/init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:relativeTo:)`](url/init(fileurlwithpath_relativeto_)~74eef8.md) — Creates a file URL that references the local file or directory at the given path, relative to a base URL. *(deprecated)*
- [`init(fileURLWithPath:isDirectory:relativeTo:)`](url/init(fileurlwithpath_isdirectory_relativeto_)~d46a95.md) — Creates a file URL that references the local file or directory at the given path, relative to a base URL. *(deprecated)*
- [`init(fileURLWithFileSystemRepresentation:isDirectory:relativeTo:)`](url/init(fileurlwithfilesystemrepresentation_isdirectory_relativeto_)~0ba9ce.md) — Creates a file URL that references the local file or directory for the file system representation of the path.
- [`init(fileReferenceLiteralResourceName:)`](url/init(filereferenceliteralresourcename_)~f85c9c.md) — Creates a URL from a playground file literal.
- [`init(filePath:directoryHint:)`](url/init(filepath_directoryhint_)~5e4850.md) — Creates a file URL that references a file path.

### Creating a file URL from a file path

- [`init(_:)`](url/init(__)~00a2b9.md) — Creates a file URL that references the local file or directory at the file path you specify. *(deprecated)*
- [`init(_:isDirectory:)`](url/init(__isdirectory_)~0ade09.md) — Creates a file URL that references the local file or directory at the file path you specify. *(deprecated)*
- [`FilePath`](../system/filepath.md) — Represents a location in the file system.

### Creating a file URL for a common directory

- [`init(for:in:appropriateFor:create:)`](url/init(for_in_appropriatefor_create_)~4ebe1a.md) — Creates a file URL for a common directory in a domain.
- [`FileManager.SearchPathDirectory`](filemanager/searchpathdirectory.md) — The location of significant directories.
- [`FileManager.SearchPathDomainMask`](filemanager/searchpathdomainmask.md) — Domain constants specifying base locations to use when you search for significant directories.

### Creating a URL by resolving a bookmark

- [`init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)`](url/init(resolvingbookmarkdata_options_relativeto_bookmarkdataisstale_)-3ic6f~8c4d08.md) — Creates a URL that refers to a location specified by resolving bookmark data.
- [`init(resolvingAliasFileAt:options:)`](url/init(resolvingaliasfileat_options_)~e98dab.md) — Creates a URL that refers to the location specified by resolving an alias file.
- [`URL.BookmarkResolutionOptions`](url/bookmarkresolutionoptions.md) — An alias for the bookmark resolution options type.
- [`NSURL.BookmarkResolutionOptions`](nsurl/bookmarkresolutionoptions.md) — Options used when resolving bookmark data.

### Creating a URL from a resource

- [`init(resource:)`](url/init(resource_)~831e13.md) — Creates a URL from a resource.

### Creating a URL by parsing

- [`init(_:strategy:)`](url/init(__strategy_)~7ee167.md) — Creates a URL instance by parsing the provided input in accordance with a parse strategy.
- [`URL.ParseStrategy`](url/parsestrategy.md) — A parse strategy for creating URLs from formatted strings.

### Accessing the parts of a URL

- [`fragment(percentEncoded:)`](url/fragment(percentencoded_)~792b54.md) — Returns the fragment component of the URL, optionally removing any percent-encoding.
- [`fragment`](url/fragment.md) — The fragment component of the URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`host(percentEncoded:)`](url/host(percentencoded_)~2ce0b2.md) — Returns the host component of the URL, optionally removing any percent-encoding.
- [`host`](url/host.md) — The host component of a URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`lastPathComponent`](url/lastpathcomponent.md) — The last path component of the URL, or an empty string if the path is an empty string.
- [`path(percentEncoded:)`](url/path(percentencoded_)~ac28d2.md) — Returns the path component of the URL, optionally removing any percent-encoding.
- [`path`](url/path.md) — The path component of the URL if the URL conforms to RFC 3986; otherwise, an empty string. *(deprecated)*
- [`password(percentEncoded:)`](url/password(percentencoded_)~627900.md) — Returns the password component of the URL, optionally removing any percent-encoding.
- [`password`](url/password.md) — The password component of the URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`pathComponents`](url/pathcomponents.md) — The path components of the URL, or an empty array if the path is an empty string.
- [`pathExtension`](url/pathextension.md) — The path extension of the URL, or an empty string if the path is an empty string.
- [`port`](url/port.md) — The port component of the URL if the URL conforms to RFC 3986; otherwise, nil.
- [`query(percentEncoded:)`](url/query(percentencoded_)~9401c0.md) — Returns the query component of the URL, optionally removing any percent-encoding.
- [`query`](url/query.md) — The query of the URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*
- [`scheme`](url/scheme.md) — The scheme of the URL.
- [`user(percentEncoded:)`](url/user(percentencoded_)~735495.md) — Returns the user component of the URL, optionally removing any percent-encoding.
- [`user`](url/user.md) — The user component of the URL if the URL conforms to RFC 3986; otherwise, nil. *(deprecated)*

### Accessing URL representations

- [`baseURL`](url/baseurl.md) — The base URL.
- [`absoluteString`](url/absolutestring.md) — The absolute string for the URL.
- [`absoluteURL`](url/absoluteurl.md) — The absolute URL.
- [`relativePath`](url/relativepath.md) — The relative path of the URL if the URL conforms to RFC 3986, otherwise nil.
- [`relativeString`](url/relativestring.md) — The relative portion of a URL.
- [`standardized`](url/standardized.md) — A version of the URL with any instances of “..” or “.” resolved in its path.
- [`standardizedFileURL`](url/standardizedfileurl.md) — A standardized version of the path of a file URL.

### Accessing resource values

- [`resourceValues(forKeys:)`](url/resourcevalues(forkeys_)~816584.md) — Returns a collection of resource values identified by the given resource keys.
- [`setResourceValues(_:)`](url/setresourcevalues(__)~c85199.md) — Sets the resource value identified by a given resource key.
- [`removeCachedResourceValue(forKey:)`](url/removecachedresourcevalue(forkey_)~ee9db7.md) — Removes the cached resource value identified by a given resource value key from the URL object.
- [`removeAllCachedResourceValues()`](url/removeallcachedresourcevalues().md) — Removes all cached resource values and all temporary resource values from the URL object.
- [`setTemporaryResourceValue(_:forKey:)`](url/settemporaryresourcevalue(__forkey_)~aa5371.md) — Sets a temporary resource value on the URL object.
- [`URLResourceKey`](urlresourcekey.md) — Keys that apply to file system URLs.
- [`URLResourceValues`](urlresourcevalues.md) — The properties that the file system resources support.

### Working with the data representation of a URL

- [`init(dataRepresentation:relativeTo:isAbsolute:)`](url/init(datarepresentation_relativeto_isabsolute_)~5ac0ec.md) — Initializes a newly created URL using the contents of the given data, relative to a base URL.
- [`dataRepresentation`](url/datarepresentation.md) — The data representation of the URL’s relativeString.

### Working with file URLs

- [`isFileURL`](url/isfileurl.md) — A Boolean that is true if the scheme is `file:`.
- [`hasDirectoryPath`](url/hasdirectorypath.md) — A Boolean that is true if the URL path represents a directory.
- [`withUnsafeFileSystemRepresentation(_:)`](url/withunsafefilesystemrepresentation(__)~31c65b.md) — Passes the URL’s path in the file system representation to a closure.
- [`resolveSymlinksInPath()`](url/resolvesymlinksinpath().md) — Resolves any symlinks in the path of a file URL.
- [`resolvingSymlinksInPath()`](url/resolvingsymlinksinpath().md) — Resolves any symlinks in the path of a file URL.
- [`standardize()`](url/standardize().md) — Standardizes the path of a file URL.

### Accessing common directories

- [`applicationDirectory`](url/applicationdirectory.md) — The standard directory for apps.
- [`applicationSupportDirectory`](url/applicationsupportdirectory.md) — The standard directory for application support files.
- [`cachesDirectory`](url/cachesdirectory.md) — The standard directory for discardable cache files.
- [`desktopDirectory`](url/desktopdirectory.md) — The standard directory for files on the desktop.
- [`documentsDirectory`](url/documentsdirectory.md) — The standard directory for document files.
- [`downloadsDirectory`](url/downloadsdirectory.md) — The standard directory for download files.
- [`libraryDirectory`](url/librarydirectory.md) — The standard directory for documentation, support, and configuration files.
- [`moviesDirectory`](url/moviesdirectory.md) — The standard directory for movie files.
- [`musicDirectory`](url/musicdirectory.md) — The standard directory for music files.
- [`picturesDirectory`](url/picturesdirectory.md) — The standard directory for image files.
- [`sharedPublicDirectory`](url/sharedpublicdirectory.md) — The standard directory for publicly shared files.
- [`temporaryDirectory`](url/temporarydirectory.md) — The standard directory for temporary files.
- [`trashDirectory`](url/trashdirectory.md) — The standard trash directory.
- [`userDirectory`](url/userdirectory.md) — The container directory of user home directories.

### Accessing home and user directories

- [`currentDirectory()`](url/currentdirectory().md) — Returns the working directory of the current process.
- [`homeDirectory`](url/homedirectory.md) — The home directory for the current user.
- [`homeDirectory(forUser:)`](url/homedirectory(foruser_)~c970c9.md) — Returns the home directory for the specified user.

### Adding path components

- [`append(path:directoryHint:)`](url/append(path_directoryhint_)~dfa8cc.md) — Appends a path to the URL, with a hint for handling directory awareness.
- [`append(component:directoryHint:)`](url/append(component_directoryhint_)~8258b6.md) — Appends a path component to the URL, with a hint for handling directory awareness.
- [`appendPathComponent(_:)`](url/appendpathcomponent(__)~cc7a72.md) — Appends a path component to the URL. *(deprecated)*
- [`appendPathComponent(_:isDirectory:)`](url/appendpathcomponent(__isdirectory_)~cb3f2e.md) — Appends a path component to the URL, specifying whether the resulting path is a directory. *(deprecated)*
- [`appending(path:directoryHint:)`](url/appending(path_directoryhint_)~33ae75.md) — Returns a URL by appending the specified path to the URL, with a hint for handling directory awareness.
- [`appending(component:directoryHint:)`](url/appending(component_directoryhint_)~d643b1.md) — Returns a URL by appending the specified path component to the URL, with a hint for handling directory awareness.
- [`appendingPathComponent(_:)`](url/appendingpathcomponent(__)~5c3c5e.md) — Returns a URL by appending the specified path component to self. *(deprecated)*
- [`appendingPathComponent(_:isDirectory:)`](url/appendingpathcomponent(__isdirectory_)~931b3e.md) — Returns a URL by appending the specified path component to self, specifying whether the resulting path is a directory. *(deprecated)*
- [`append(components:directoryHint:)`](url/append(components_directoryhint_)~49e989.md) — Appends multiple path components to the URL, with a hint for handling directory awareness.
- [`appending(components:directoryHint:)`](url/appending(components_directoryhint_)~41ed14.md) — Returns a new URL by appending multiple path components to the URL, with a hint for handling directory awareness.
- [`appendPathComponent(_:conformingTo:)`](url/appendpathcomponent(__conformingto_)~a22369.md) — Appends a path component to the URL that conforms to a uniform type identifier.
- [`appendingPathComponent(_:conformingTo:)`](url/appendingpathcomponent(__conformingto_)~2a0848.md) — Returns a URL by appending the specified path component that conforms to a uniform type identifier.

### Adding a path extension

- [`appendPathExtension(_:)`](url/appendpathextension(__)~cbc84f.md) — Appends the specified path extension to self.
- [`appendingPathExtension(_:)`](url/appendingpathextension(__)~b0cea5.md) — Returns a URL by appending the specified path extension to self.
- [`appendPathExtension(for:)`](url/appendpathextension(for_)~afb321.md) — Appends the preferred path extension for the type you specify.
- [`appendingPathExtension(for:)`](url/appendingpathextension(for_)~a441a7.md) — Returns a URL by appending the preferred path extension for the type you specify to the URL’s last path component.

### Adding query items

- [`append(queryItems:)`](url/append(queryitems_)~5a0791.md) — Appends a list of query items to the URL.
- [`appending(queryItems:)`](url/appending(queryitems_)~c7cf62.md) — Returns a new URL formed by appending a list of query items to the URL.
- [`URLQueryItem`](urlqueryitem.md) — A single name-value pair from the query portion of a URL.

### Removing path components

- [`deleteLastPathComponent()`](url/deletelastpathcomponent().md) — Returns a URL constructed by removing the last path component of self.
- [`deletingLastPathComponent()`](url/deletinglastpathcomponent().md) — Returns a URL constructed by removing the last path component of self.

### Removing a path extension

- [`deletePathExtension()`](url/deletepathextension().md) — Returns a URL constructed by removing any path extension.
- [`deletingPathExtension()`](url/deletingpathextension().md) — Returns a URL constructed by removing any path extension.

### Creating bookmarks

- [`bookmarkData(options:includingResourceValuesForKeys:relativeTo:)`](url/bookmarkdata(options_includingresourcevaluesforkeys_relativeto_)~9760a9.md) — Returns bookmark data for the URL, created with specified options and resource values.
- [`bookmarkData(withContentsOf:)`](url/bookmarkdata(withcontentsof_)~9b604e.md) — Initializes and returns bookmark data derived from an alias file pointed to by a specified URL.
- [`writeBookmarkData(_:to:)`](url/writebookmarkdata(__to_)~124796.md) — Creates an alias file on disk at a specified location with specified bookmark data.
- [`resourceValues(forKeys:fromBookmarkData:)`](url/resourcevalues(forkeys_frombookmarkdata_)~605790.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`URL.BookmarkCreationOptions`](url/bookmarkcreationoptions.md) — An alias for bookmark creation options.
- [`NSURL.BookmarkCreationOptions`](nsurl/bookmarkcreationoptions.md) — Options used when creating bookmark data.

### Checking reachability

- [`checkResourceIsReachable()`](url/checkresourceisreachable().md) — Returns whether the URL’s resource exists and is reachable.

### Loading URL contents asynchronously

- [`resourceBytes`](url/resourcebytes.md) — The URL’s resource data, as an asynchronous sequence of bytes.
- [`lines`](url/lines.md) — The URL’s resource data, as an asynchronous sequence of lines of text.
- [`URL.AsyncBytes`](url/asyncbytes.md) — An asynchronous sequence of bytes loaded from the URL.

### Working with promised items

- [`checkPromisedItemIsReachable()`](url/checkpromiseditemisreachable().md) — Returns whether the promised item URL’s resource exists and is reachable.
- [`promisedItemResourceValues(forKeys:)`](url/promiseditemresourcevalues(forkeys_)~43aeb7.md) — Gets resource values from URLs of ‘promised’ items.

### Working with security scoped resources

- [`startAccessingSecurityScopedResource()`](url/startaccessingsecurityscopedresource().md) — Given a url created by resolving a bookmark data created with security scope, make the resource referenced by the url accessible to the process.
- [`stopAccessingSecurityScopedResource()`](url/stopaccessingsecurityscopedresource().md) — Revokes the access granted to the url by a prior successful call to the complementary start function.

### Describing a URL

- [`customPlaygroundQuickLook`](url/customplaygroundquicklook.md) — A playground quicklook for the URL. *(deprecated)*

### Formatting a URL

- [`formatted()`](url/formatted().md) — Formats the URL using a default format style.
- [`formatted(_:)`](url/formatted(__)~a4aaa2.md) — Formats the URL, using the provided format style.
- [`URL.FormatStyle`](url/formatstyle.md) — A structure that converts between URL instances and their textual representations.

### Using reference types

- [`NSURL`](nsurl.md) — An object that represents the location of a resource, such as an item on a remote server or the path to a local file.

### App Intents support

- [`defaultResolverSpecification`](url/defaultresolverspecification.md) — The default resolver specification that the App Intents framework uses.
- [`URL.Specification`](url/specification.md) — The specification type for conforming with App Intents.
- [`URL.UnwrappedType`](url/unwrappedtype.md) — The core type for conforming with App Intents.
- [`URL.ValueType`](url/valuetype.md) — The value type for conforming with App Intents.

### Structures

- [`URL.Template`](url/template.md) — A template for constructing a URL from variable expansions.

### Initializers

- [`init(template:variables:)`](url/init(template_variables_)~f0f224.md) — Creates a new `URL` by expanding the RFC 6570 template and variables.

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`CustomURLRepresentationParameterConvertible`](../appintents/customurlrepresentationparameterconvertible.md) — An interface that allows a type to express its contents in a URL representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`IntentValueConvertible`](../appintents/intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](../appintents/intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Transferable`](../coretransferable/transferable.md) — A protocol that describes how a type interacts with transport APIs such as drag and drop or copy and paste.

## See Also

### URLs

- [`URLComponents`](urlcomponents.md) — A structure that parses URLs into and constructs URLs from their constituent parts.
- [`URLQueryItem`](urlqueryitem.md) — A single name-value pair from the query portion of a URL.
