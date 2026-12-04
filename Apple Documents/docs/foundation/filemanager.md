---
title: "FileManager"
path: /documentation/foundation/filemanager
url: https://developer.apple.com/documentation/foundation/filemanager
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileManager

*Class*

A convenient interface to the contents of the file system, and the primary means of interacting with it.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class FileManager
```

## Mentioned in

- [About Apple File System](about-apple-file-system.md)
- [Using the file system effectively](using-the-file-system-effectively.md)
- [Optimizing Your App’s Data for iCloud Backup](optimizing-your-app-s-data-for-icloud-backup.md)

## Overview

A file manager object lets you examine the contents of the file system and make changes to it. The [`FileManager`](filemanager.md) class provides convenient access to a shared file manager object that is suitable for most types of file-related manipulations. A file manager object is typically your primary mode of interaction with the file system. You use it to locate, create, copy, and move files and directories. You also use it to get information about a file or directory or change some of its attributes.

When specifying the location of files, you can use either [`NSURL`](nsurl.md) or [`NSString`](nsstring.md) objects. The use of the [`NSURL`](nsurl.md) class is generally preferred for specifying file-system items because URLs can convert path information to a more efficient representation internally. You can also obtain a bookmark from an [`NSURL`](nsurl.md) object, which is similar to an alias and offers a more sure way of locating the file or directory later.

If you are moving, copying, linking, or removing files or directories, you can use a delegate in conjunction with a file manager object to manage those operations. The delegate’s role is to affirm the operation and to decide whether to proceed when errors occur. In macOS 10.7 and later, the delegate must conform to the [`FileManagerDelegate`](filemanagerdelegate.md) protocol.

In iOS 5.0 and later and in macOS 10.7 and later, [`FileManager`](filemanager.md) includes methods for managing items stored in iCloud. Files and directories tagged for cloud storage are synced to iCloud so that they can be made available to the user’s iOS devices and Macintosh computers. Changes to an item in one location are propagated to all other locations to ensure the items stay in sync.

### Sync control

A [package](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFBundles/DocumentPackages/DocumentPackages.html#//apple_ref/doc/uid/10000123i-CH106-SW1) is a directory that the system presents as a single file to the person using the device. Apps with documents that contain multiple files can use packages to manage contents like media assets. In iOS 26 and macOS 26 and later, [`FileManager`](filemanager.md) introduces methods for controlling how a file provider syncs these items. By pausing sync when your app opens a package and resuming when it closes, your app can prevent the file provider from changing the contents of the package in unexpected ways, which potentially leaves the document in an inconsistent state. You can also use this pause and resume API on regular “flat” files.

### Threading considerations

The methods of the shared [`FileManager`](filemanager.md) object can be called from multiple threads safely. However, if you use a delegate to receive notifications about the status of move, copy, remove, and link operations, you should create a unique instance of the file manager object, assign your delegate to that object, and use that file manager to initiate your operations.

## Topics

### Creating a file manager

- [`init(authorization:)`](filemanager/init(authorization_)~1386ac.md) — Initializes a file manager object that is authorized to perform privileged file system operations.
- [`default`](filemanager/default.md) — The shared file manager object for the process.

### Accessing user directories

- [`homeDirectoryForCurrentUser`](filemanager/homedirectoryforcurrentuser.md) — The home directory for the current user.
- [`NSHomeDirectory()`](nshomedirectory().md) — Returns the path to either the user’s or application’s home directory, depending on the platform.
- [`NSUserName()`](nsusername().md) — Returns the logon name of the current user.
- [`NSFullUserName()`](nsfullusername().md) — Returns a string containing the full name of the current user.
- [`homeDirectory(forUser:)`](filemanager/homedirectory(foruser_)~c970c9.md) — Returns the home directory for the specified user.
- [`NSHomeDirectoryForUser(_:)`](nshomedirectoryforuser(__)~1b0d22.md) — Returns the path to a given user’s home directory.
- [`temporaryDirectory`](filemanager/temporarydirectory.md) — The temporary directory for the current user.
- [`NSTemporaryDirectory()`](nstemporarydirectory().md) — Returns the path of the temporary directory for the current user.

### Locating system directories

- [`url(for:in:appropriateFor:create:)`](filemanager/url(for_in_appropriatefor_create_)~976d40.md) — Locates and optionally creates the specified common directory in a domain.
- [`urls(for:in:)`](filemanager/urls(for_in_)~7e07ad.md) — Returns an array of URLs for the specified common directory in the requested domains.
- [`NSSearchPathForDirectoriesInDomains(_:_:_:)`](nssearchpathfordirectoriesindomains(______)~97a2d3.md) — Creates a list of directory search paths.
- [`NSOpenStepRootDirectory()`](nsopensteprootdirectory().md) — Returns the root directory of the user’s system.

### Locating application group container directories

- [`containerURL(forSecurityApplicationGroupIdentifier:)`](filemanager/containerurl(forsecurityapplicationgroupidentifier_)~319df2.md) — Returns the container directory associated with the specified security application group identifier.
- [`App Groups Entitlement`](../bundleresources/entitlements/com.apple.security.application-groups.md) — A list of identifiers specifying the groups your app belongs to.

### Discovering directory contents

- [`contentsOfDirectory(at:includingPropertiesForKeys:options:)`](filemanager/contentsofdirectory(at_includingpropertiesforkeys_options_)~4ccfb3.md) — Performs a shallow search of the specified directory and returns URLs for the contained items.
- [`contentsOfDirectory(atPath:)`](filemanager/contentsofdirectory(atpath_)~e631cc.md) — Performs a shallow search of the specified directory and returns the paths of any contained items.
- [`enumerator(at:includingPropertiesForKeys:options:errorHandler:)`](filemanager/enumerator(at_includingpropertiesforkeys_options_errorhandler_)~0abbd0.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified URL.
- [`enumerator(atPath:)`](filemanager/enumerator(atpath_)~4044b3.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified path.
- [`FileManager.DirectoryEnumerator`](filemanager/directoryenumerator.md) — An object that enumerates the contents of a directory.
- [`mountedVolumeURLs(includingResourceValuesForKeys:options:)`](filemanager/mountedvolumeurls(includingresourcevaluesforkeys_options_)~830c96.md) — Returns an array of URLs that identify the mounted volumes available on the device.
- [`FileManager.VolumeEnumerationOptions`](filemanager/volumeenumerationoptions.md) — Options for enumerating mounted volumes with the [`mountedVolumeURLs(includingResourceValuesForKeys:options:)`](filemanager/mountedvolumeurls(includingresourcevaluesforkeys_options_)~830c96.md) method.
- [`subpathsOfDirectory(atPath:)`](filemanager/subpathsofdirectory(atpath_)~835e75.md) — Performs a deep enumeration of the specified directory and returns the paths of all of the contained subdirectories.
- [`subpaths(atPath:)`](filemanager/subpaths(atpath_)~cad2cf.md) — Returns an array of strings identifying the paths for all items in the specified directory.

### Creating and deleting items

- [`createDirectory(at:withIntermediateDirectories:attributes:)`](filemanager/createdirectory(at_withintermediatedirectories_attributes_)~7f580d.md) — Creates a directory with the given attributes at the specified URL.
- [`createDirectory(atPath:withIntermediateDirectories:attributes:)`](filemanager/createdirectory(atpath_withintermediatedirectories_attributes_)~6f2a56.md) — Creates a directory with given attributes at the specified path.
- [`createFile(atPath:contents:attributes:)`](filemanager/createfile(atpath_contents_attributes_)~51eff2.md) — Creates a file with the specified content and attributes at the given location.
- [`removeItem(at:)`](filemanager/removeitem(at_)~0838bf.md) — Removes the file or directory at the specified URL.
- [`removeItem(atPath:)`](filemanager/removeitem(atpath_)~f71643.md) — Removes the file or directory at the specified path.
- [`trashItem(at:resultingItemURL:)`](filemanager/trashitem(at_resultingitemurl_)~9760f3.md) — Moves an item to the trash.

### Replacing items

- [`replaceItemAt(_:withItemAt:backupItemName:options:)`](filemanager/replaceitemat(__withitemat_backupitemname_options_)~686b1b.md) — Replaces the contents of the item at the specified URL in a manner that ensures no data loss occurs.
- [`replaceItem(at:withItemAt:backupItemName:options:resultingItemURL:)`](filemanager/replaceitem(at_withitemat_backupitemname_options_resultingitemurl_)~9c845a.md) — Replaces the contents of the item at the specified URL in a manner that ensures no data loss occurs.
- [`FileManager.ItemReplacementOptions`](filemanager/itemreplacementoptions.md) — Options for specifying the behavior of file replacement operations.

### Moving and copying items

- [`copyItem(at:to:)`](filemanager/copyitem(at_to_)~04bff5.md) — Copies the file at the specified URL to a new location synchronously.
- [`copyItem(atPath:toPath:)`](filemanager/copyitem(atpath_topath_)~9685e9.md) — Copies the item at the specified path to a new location synchronously.
- [`moveItem(at:to:)`](filemanager/moveitem(at_to_)~00f9c0.md) — Moves the file or directory at the specified URL to a new location synchronously.
- [`moveItem(atPath:toPath:)`](filemanager/moveitem(atpath_topath_)~436591.md) — Moves the file or directory at the specified path to a new location synchronously.

### Managing iCloud-based items

- [`ubiquityIdentityToken`](filemanager/ubiquityidentitytoken.md) — An opaque token that represents the current user’s iCloud Drive Documents identity.
- [`url(forUbiquityContainerIdentifier:)`](filemanager/url(forubiquitycontaineridentifier_)~ff67bf.md) — Returns the URL for the iCloud container associated with the specified identifier and establishes access to that container.
- [`isUbiquitousItem(at:)`](filemanager/isubiquitousitem(at_)~ffad19.md) — Returns a Boolean indicating whether the item is targeted for storage in iCloud.
- [`setUbiquitous(_:itemAt:destinationURL:)`](filemanager/setubiquitous(__itemat_destinationurl_)~7bd104.md) — Indicates whether the item at the specified URL should be stored in iCloud.
- [`startDownloadingUbiquitousItem(at:)`](filemanager/startdownloadingubiquitousitem(at_)~ef4a95.md) — Starts downloading (if necessary) the specified item to the local system.
- [`evictUbiquitousItem(at:)`](filemanager/evictubiquitousitem(at_)~5e2339.md) — Removes the local copy of the specified item that’s stored in iCloud.
- [`url(forPublishingUbiquitousItemAt:expiration:)`](filemanager/url(forpublishingubiquitousitemat_expiration_)~0a9e45.md) — Returns a URL that can be emailed to users to allow them to download a copy of a flat file item from iCloud.

### Accessing file provider services

- [`getFileProviderServicesForItem(at:completionHandler:)`](filemanager/getfileproviderservicesforitem(at_completionhandler_)~a73c02.md) — Returns the services provided by the File Provider extension that manages the item at the given URL.
- [`NSFileProviderService`](nsfileproviderservice.md) — A service that provides a custom communication channel between your app and a File Provider extension.
- [`NSFileProviderServiceName`](nsfileproviderservicename.md) — The name used to identify a File Provider service.

### Controlling file provider synchronization

- [`NSFileManagerSupportedSyncControls`](nsfilemanagersupportedsynccontrols.md) — An option set of the sync controls available for an item.
- [`pauseSyncForUbiquitousItem(at:completionHandler:)`](filemanager/pausesyncforubiquitousitem(at_completionhandler_)~93ae2d.md) — Asynchronously pauses sync of an item at the given URL.
- [`resumeSyncForUbiquitousItem(at:with:completionHandler:)`](filemanager/resumesyncforubiquitousitem(at_with_completionhandler_)~a3e989.md) — Asynchronously resumes the sync on a paused item using the given resume behavior.
- [`NSFileManagerResumeSyncBehavior`](nsfilemanagerresumesyncbehavior.md) — The behaviors the file manager can apply to resolve conflicts when resuming a sync.
- [`fetchLatestRemoteVersionOfItem(at:completionHandler:)`](filemanager/fetchlatestremoteversionofitem(at_completionhandler_)~7cf714.md) — Asynchronously fetches the latest remote version of a given item from the server.
- [`NSFileVersion`](nsfileversion.md) — A snapshot of a file at a specific point in time.
- [`uploadLocalVersionOfUbiquitousItem(at:withConflictResolutionPolicy:completionHandler:)`](filemanager/uploadlocalversionofubiquitousitem(at_withconflictresolutionpolicy_completionhandler_)~e13465.md) — Asynchronously uploads the local version of the item using the provided conflict resolution policy.
- [`NSFileManagerUploadLocalVersionConflictPolicy`](nsfilemanageruploadlocalversionconflictpolicy.md) — The policies the file manager can apply to resolve conflicts when uploading a local version of a file.

### Creating symbolic and hard links

- [`createSymbolicLink(at:withDestinationURL:)`](filemanager/createsymboliclink(at_withdestinationurl_)~dd0a51.md) — Creates a symbolic link at the specified URL that points to an item at the given URL.
- [`createSymbolicLink(atPath:withDestinationPath:)`](filemanager/createsymboliclink(atpath_withdestinationpath_)~264c1d.md) — Creates a symbolic link that points to the specified destination.
- [`linkItem(at:to:)`](filemanager/linkitem(at_to_)~36f196.md) — Creates a hard link between the items at the specified URLs.
- [`linkItem(atPath:toPath:)`](filemanager/linkitem(atpath_topath_)~da1509.md) — Creates a hard link between the items at the specified paths.
- [`destinationOfSymbolicLink(atPath:)`](filemanager/destinationofsymboliclink(atpath_)~a5e734.md) — Returns the path of the item pointed to by a symbolic link.

### Determining access to files

- [`fileExists(atPath:)`](filemanager/fileexists(atpath_)~376b83.md) — Returns a Boolean value that indicates whether a file or directory exists at a specified path.
- [`fileExists(atPath:isDirectory:)`](filemanager/fileexists(atpath_isdirectory_)~c9e3e1.md) — Returns a Boolean value that indicates whether a file or directory exists at a specified path.
- [`isReadableFile(atPath:)`](filemanager/isreadablefile(atpath_)~b32827.md) — Returns a Boolean value that indicates whether the invoking object appears able to read a specified file.
- [`isWritableFile(atPath:)`](filemanager/iswritablefile(atpath_)~159ac4.md) — Returns a Boolean value that indicates whether the invoking object appears able to write to a specified file.
- [`isExecutableFile(atPath:)`](filemanager/isexecutablefile(atpath_)~38b842.md) — Returns a Boolean value that indicates whether the operating system appears able to execute a specified file.
- [`isDeletableFile(atPath:)`](filemanager/isdeletablefile(atpath_)~973525.md) — Returns a Boolean value that indicates whether the invoking object appears able to delete a specified file.

### Getting and setting attributes

- [`componentsToDisplay(forPath:)`](filemanager/componentstodisplay(forpath_)~2c254e.md) — Returns an array of strings representing the user-visible components of a given path.
- [`displayName(atPath:)`](filemanager/displayname(atpath_)~ecc4fe.md) — Returns the display name of the file or directory at a specified path.
- [`attributesOfItem(atPath:)`](filemanager/attributesofitem(atpath_)~9cff63.md) — Returns the attributes of the item at a given path.
- [`attributesOfFileSystem(forPath:)`](filemanager/attributesoffilesystem(forpath_)~1ad962.md) — Returns a dictionary that describes the attributes of the mounted file system on which a given path resides.
- [`setAttributes(_:ofItemAtPath:)`](filemanager/setattributes(__ofitematpath_)~eb052f.md) — Sets the attributes of the specified file or directory.

### Getting and comparing file contents

- [`contents(atPath:)`](filemanager/contents(atpath_)~5def92.md) — Returns the contents of the file at the specified path.
- [`contentsEqual(atPath:andPath:)`](filemanager/contentsequal(atpath_andpath_)~1a4b13.md) — Returns a Boolean value that indicates whether the files or directories in specified paths have the same contents.

### Getting the relationship between items

- [`getRelationship(_:ofDirectoryAt:toItemAt:)`](filemanager/getrelationship(__ofdirectoryat_toitemat_)~3e96e2.md) — Determines the type of relationship that exists between a directory and an item.
- [`getRelationship(_:of:in:toItemAt:)`](filemanager/getrelationship(__of_in_toitemat_)~b513b7.md) — Determines the type of relationship that exists between a system directory and the specified item.
- [`FileManager.URLRelationship`](filemanager/urlrelationship.md) — Constants indicating the relationship between a directory and an item.

### Converting file paths to strings

- [`fileSystemRepresentation(withPath:)`](filemanager/filesystemrepresentation(withpath_)~969b66.md) — Returns a C-string representation of a given path that properly encodes Unicode strings for use by the file system.
- [`string(withFileSystemRepresentation:length:)`](filemanager/string(withfilesystemrepresentation_length_)~9fa4ef.md) — Returns an [`NSString`](nsstring.md) object whose contents are derived from the specified C-string path.

### Managing the delegate

- [`delegate`](filemanager/delegate.md) — The delegate of the file manager object.

### Managing the current directory

- [`changeCurrentDirectoryPath(_:)`](filemanager/changecurrentdirectorypath(__)~874f8d.md) — Changes the path of the current working directory to the specified path.
- [`currentDirectoryPath`](filemanager/currentdirectorypath.md) — The path to the program’s current directory.

### Unmounting volumes

- [`unmountVolume(at:options:completionHandler:)`](filemanager/unmountvolume(at_options_completionhandler_)~ad772d.md) — Starts the process of unmounting the specified volume.
- [`FileManager.UnmountOptions`](filemanager/unmountoptions.md) — Options that specify the behavior of an unmount operation.
- [`NSFileManagerUnmountDissentingProcessIdentifierErrorKey`](nsfilemanagerunmountdissentingprocessidentifiererrorkey.md) — The process identifier of the process that prevented a volume from unmounting.

### Working with HFS file types

- [`NSFileTypeForHFSTypeCode(_:)`](nsfiletypeforhfstypecode(__)~294160.md) — Returns a string encoding a file type code.
- [`NSHFSTypeCodeFromFileType(_:)`](nshfstypecodefromfiletype(__)~2af043.md) — Returns a file type code.
- [`NSHFSTypeOfFile(_:)`](nshfstypeoffile(__)~02187b.md) — Returns a string encoding a file type.

### Determining resource fork support

- [`NSFoundationVersionWithFileManagerResourceForkSupport`](nsfoundationversionwithfilemanagerresourceforksupport.md) — The version of the Foundation framework in which `NSFileManager` first supported resource forks.

### Working with notifications

- [`NSUbiquityIdentityDidChange`](nsnotification/name-swift.struct/nsubiquityidentitydidchange.md) — Sent after the iCloud (“ubiquity”) identity has changed.

### Working with notification messages

- [`FileManager.UbiquityIdentityDidChangeMessage`](filemanager/ubiquityidentitydidchangemessage.md) — A message a file manager sends after the iCloud (“ubiquity”) identity changes.

### Supporting Types

- [`FileManager.DirectoryEnumerationOptions`](filemanager/directoryenumerationoptions.md) — Options for enumerating the contents of directories.
- [`FileManager.SearchPathDirectory`](filemanager/searchpathdirectory.md) — The location of significant directories.
- [`FileManager.SearchPathDomainMask`](filemanager/searchpathdomainmask.md) — Domain constants specifying base locations to use when you search for significant directories.
- [`FileAttributeKey`](fileattributekey.md) — Keys in dictionaries used to get and set file attributes.
- [`FileAttributeType`](fileattributetype.md) — Values representing a file’s type attribute.
- [`FileProtectionType`](fileprotectiontype.md) — Protection level values that can be associated with a file attribute key.
- [`URLFileProtection`](urlfileprotection.md) — Protection-level values for a URL resource key.

### Deprecated Methods

- [`changeFileAttributes(_:atPath:)`](filemanager/changefileattributes(__atpath_)~af01ca.md) — Changes the attributes of a given file or directory. *(deprecated)*
- [`fileAttributes(atPath:traverseLink:)`](filemanager/fileattributes(atpath_traverselink_)~590d1c.md) — Returns a dictionary that describes the POSIX attributes of the file specified at a given. *(deprecated)*
- [`fileSystemAttributes(atPath:)`](filemanager/filesystemattributes(atpath_)~fa6a52.md) — Returns a dictionary that describes the attributes of the mounted file system on which a given path resides. *(deprecated)*
- [`directoryContents(atPath:)`](filemanager/directorycontents(atpath_)~0b81ba.md) — Returns the directories and files (including symbolic links) contained in a given directory. *(deprecated)*
- [`createDirectory(atPath:attributes:)`](filemanager/createdirectory(atpath_attributes_)~004009.md) — Creates a directory (without contents) at a given path with given attributes. *(deprecated)*
- [`createSymbolicLink(atPath:pathContent:)`](filemanager/createsymboliclink(atpath_pathcontent_)~a66710.md) — Creates a symbolic link identified by a given path that refers to a given location. *(deprecated)*
- [`pathContentOfSymbolicLink(atPath:)`](filemanager/pathcontentofsymboliclink(atpath_)~d5eb5c.md) — Returns the path of the directory or file that a symbolic link at a given path refers to. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](../objectivec/nsobject-swift.class/filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
- [`fileManager(_:willProcessPath:)`](../objectivec/nsobject-swift.class/filemanager(__willprocesspath_)~4d21a0.md) — An `NSFileManager` object sends this message to a handler immediately before attempting to move, copy, rename, or delete, or before attempting to link to a given path. *(deprecated)*
- [`replaceItemAtURL(originalItemURL:withItemAtURL:backupItemName:options:)`](filemanager/replaceitematurl(originalitemurl_withitematurl_backupitemname_options_)~999647.md) — Replaces the contents of the item at the specified URL in a manner that ensures no data loss occurs. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### File system operations

- [Improving performance and stability when accessing the file system](improving-performance-and-stability-when-accessing-the-file-system.md) — Prevent data loss and app crashes by interacting with the file system in a coordinated, asynchronous manner and by avoiding unnecessary disk I/O.
- [Using the file system effectively](using-the-file-system-effectively.md) — Gain access to benefits like automatic backup or purging by using purpose-built directories provided by the system.
- [`FileManagerDelegate`](filemanagerdelegate.md) — The interface a file manager’s delegate uses to intervene during operations or if an error occurs.
- [About Apple File System](about-apple-file-system.md) — Use high-level APIs to get the most out of Apple File System.
