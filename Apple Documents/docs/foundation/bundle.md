---
title: "Bundle"
path: /documentation/foundation/bundle
url: https://developer.apple.com/documentation/foundation/bundle
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Bundle

*Class*

A representation of the code and resources stored in a bundle directory on disk.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class Bundle
```

## Overview

Apple uses bundles to represent apps, frameworks, plug-ins, and many other specific types of content. Bundles organize their contained resources into well-defined subdirectories, and bundle structures vary depending on the platform and the type of the bundle. By using a bundle object, you can access a bundle’s resources without knowing the structure of the bundle. The bundle object provides a single interface for locating items, taking into account the bundle structure, user preferences, available localizations, and other relevant factors.

Any executable can use a bundle object to locate resources, either inside an app’s bundle or in a known bundle located elsewhere. You don’t use a bundle object to locate files in a container directory or in other parts of the file system.

The general pattern for using a bundle object is as follows:

1. Create a bundle object for the intended bundle directory.
2. Use the methods of the bundle object to locate or load the needed resource.
3. Use other system APIs to interact with the resource.

Some types of frequently used resources can be located and opened without a bundle. For example, when loading images, you store images in asset catalogs and load them using the [`init(named:)`](../uikit/uiimage/init(named_)~8e2b57.md) methods of [`UIImage`](../uikit/uiimage.md) or [`NSImage`](../appkit/nsimage.md). Similarly, for string resources, you use [`NSLocalizedString`](nslocalizedstring.md) to load individual strings instead of loading the entire `.strings` file yourself.

> **Note**
>
> Unlike some other Foundation classes with corresponding Core Foundation names (such as [`NSString`](nsstring.md) and [`CFString`](../corefoundation/cfstring.md)), [`Bundle`](bundle.md) objects cannot be cast to [`CFBundle`](../corefoundation/cfbundle.md) references. If you need functionality provided by [`CFBundle`](../corefoundation/cfbundle.md), you can still create a [`CFBundle`](../corefoundation/cfbundle.md) and use the [`CFBundle`](../corefoundation/cfbundle.md) API. See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information.

### Finding and Opening a Bundle

Before you can locate a resource, you must first specify which bundle contains it. The [`Bundle`](bundle.md) class has many constructors, but the one you use most often is [`main`](bundle/main.md). The main bundle represents the bundle directory that contains the currently executing code. So for an app, the main bundle object gives you access to the resources that shipped with your app.

If your app interacts directly with plug-ins, frameworks, or other bundled content, you can use other methods of this class to create appropriate bundle objects. You can always create bundle objects from a known URL or path, but other methods make it easier to access bundles your app is already using. For example, if you link to a framework, you can use the [`init(for:)`](bundle/init(for_)~a03a81.md) method to locate the framework bundle based on a class defined in that framework.

**Swift**

```swift
// Get the app's main bundle
let mainBundle = Bundle.main

// Get the bundle containing the specified private class.
let myBundle = Bundle(for: NSClassFromString("MyPrivateClass")!)
```

**Objective-C**

```objc
// Get the app's main bundle
NSBundle *main = [NSBundle mainBundle];

// Get the bundle containing the specified private class.
NSBundle *myBundle = [NSBundle bundleForClass:[MyPrivateClass class]];
```

In Swift, use the [`bundle()`](bundle().md) macro to insert a bundle instance appropriate to the current execution context, whether an app, app extension, framework, or Swift package.

### Locating Resources in a Bundle

You use [`Bundle`](bundle.md) objects to obtain the location of specific resources inside the bundle. When looking for resources, you provide the name of the resource and its type at a minimum. For resources in a specific subdirectory, you can also specify that directory. After locating the resource, the bundle routines return a path string or URL that you can use to open the file.

Locating a single resource in a bundle

```objc
NSBundle *main = [NSBundle mainBundle];
NSString *resourcePath = [main pathForResource:@"Seagull" ofType:@"jpg"];
```

Bundle objects follow a specific search pattern when looking for resources on disk. Global resources—that is, resources not in a language-specific `.lproj` directory—are returned first, followed by region- and language-specific resources. This search pattern means that the bundle looks for resources in the following order:

1. Global (nonlocalized) resources
2. Region-specific localized resources (based on the user’s region preferences)
3. Language-specific localized resources (based on the user’s language preferences)
4. Development language resources (as specified by the [CFBundleDevelopmentRegion](https://developer.apple.com/library/archive/documentation/General/Reference/InfoPlistKeyReference/Articles/CoreFoundationKeys.html#//apple_ref/doc/uid/20001431-130430) key in the bundle’s Info.plist file)

Because global resources take precedence over language-specific resources, you should never include both a global and localized version of a given resource in your app. When a global version of a resource exists, language-specific versions are never returned. The reason for this precedence is performance. If localized resources were searched first, the bundle object might waste time searching for a nonexistent localized resource before returning the global resource.

> **Important**
>
>  Bundle objects always consider case when searching for resource files, even on file systems that support case-insensitive filenames. Always make sure that you specify filenames with case sensitivity in mind.

When locating resource files, the bundle object automatically considers many standard filename modifiers when determining which file to return. Resources may be tagged for a specific device (`~iphone`, `~ipad`) or for a specific screen resolution (`@2x`, `@3x`). Do not include these modifiers when specifying the name of the resource you want. The bundle object selects the file that is most appropriate for the underlying device. For more information, see [App Icons on iPhone, iPad and Apple Watch](https://developer.apple.com/library/archive/qa/qa1686/_index.html#//apple_ref/doc/uid/DTS40009882).

### Understanding Bundle Structures

Bundle structures vary depending on the target platform and the type of bundle you are building. The [`Bundle`](bundle.md) class hides this underlying structure in most (but not all) cases. Many of the methods you use to load resources from a bundle automatically locate the appropriate starting directory and look for resources in known places. You can also use the methods and properties of this class to get the location of known bundle directories and to retrieve resources specifically from those directories.

For information about the bundle structure of iOS and macOS apps, see [Bundle Programming Guide](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFBundles/Introduction/Introduction.html#//apple_ref/doc/uid/10000123i). For information about the structure of framework bundles, see [Framework Programming Guide](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPFrameworks/Frameworks.html#//apple_ref/doc/uid/10000183i). For information about the structure of macOS plug-ins, see [Code Loading Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/LoadingCode/LoadingCode.html#//apple_ref/doc/uid/10000052i).

## Topics

### Getting standard bundle objects

- [`main`](bundle/main.md) — Returns the bundle object that contains the current executable.
- [`allFrameworks`](bundle/allframeworks.md) — Returns an array of all of the application’s bundles that represent frameworks.
- [`allBundles`](bundle/allbundles.md) — Returns an array of all the application’s non-framework bundles.

### Creating and initializing a bundle

- [`init(url:)`](bundle/init(url_)-a2t0~7476a9.md) — Returns an `NSBundle` object that corresponds to the specified file URL.
- [`init(for:)`](bundle/init(for_)~a03a81.md) — Returns the `NSBundle` object with which the specified class is associated.
- [`init(identifier:)`](bundle/init(identifier_)~f2299b.md) — Returns the `NSBundle` instance that has the specified bundle identifier.
- [`init(path:)`](bundle/init(path_)~ff8356.md) — Returns an `NSBundle` object initialized to correspond to the specified directory.

### Loading nib files

- [`loadNibNamed(_:owner:options:)`](bundle/loadnibnamed(__owner_options_)~3dc30e.md) — Unarchives the contents of a nib file located in the receiver’s bundle.
- [`loadNibNamed(_:owner:topLevelObjects:)`](bundle/loadnibnamed(__owner_toplevelobjects_)~86ab6a.md) — Loads a nib from the bundle with the specified file name and owner.

### Finding resource files

- [`url(forResource:withExtension:subdirectory:)`](bundle/url(forresource_withextension_subdirectory_)~69097b.md) — Returns the file URL for the resource file identified by the specified name and extension and residing in a given bundle directory.
- [`url(forResource:withExtension:)`](bundle/url(forresource_withextension_)~1c53b0.md) — Returns the file URL for the resource identified by the specified name and file extension.
- [`urls(forResourcesWithExtension:subdirectory:)`](bundle/urls(forresourceswithextension_subdirectory_)~874223.md) — Returns an array of file URLs for all resources identified by the specified file extension and located in the specified bundle subdirectory.
- [`url(forResource:withExtension:subdirectory:localization:)`](bundle/url(forresource_withextension_subdirectory_localization_)~a094a3.md) — Returns the file URL for the resource identified by the specified name and file extension, located in the specified bundle subdirectory, and limited to global resources and those associated with the specified localization.
- [`urls(forResourcesWithExtension:subdirectory:localization:)`](bundle/urls(forresourceswithextension_subdirectory_localization_)~753f17.md) — Returns an array containing the file URLs for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, and limited to global resources and those associated with the specified localiza...
- [`url(forResource:withExtension:subdirectory:in:)`](bundle/url(forresource_withextension_subdirectory_in_)~d2d560.md) — Creates and returns a file URL for the resource with the specified name and extension in the specified bundle.
- [`urls(forResourcesWithExtension:subdirectory:in:)`](bundle/urls(forresourceswithextension_subdirectory_in_)~43cdf0.md) — Returns an array containing the file URLs for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, within the specified bundle.
- [`path(forResource:ofType:)`](bundle/path(forresource_oftype_)~a0c9d9.md) — Returns the full pathname for the resource identified by the specified name and file extension.
- [`path(forResource:ofType:inDirectory:)`](bundle/path(forresource_oftype_indirectory_)-swift.method~845d66.md) — Returns the full pathname for the resource identified by the specified name and file extension and located in the specified bundle subdirectory.
- [`path(forResource:ofType:inDirectory:forLocalization:)`](bundle/path(forresource_oftype_indirectory_forlocalization_)~f21346.md) — Returns the full pathname for the resource identified by the specified name and file extension, located in the specified bundle subdirectory, and limited to global resources and those associated with the specified localization.
- [`paths(forResourcesOfType:inDirectory:)`](bundle/paths(forresourcesoftype_indirectory_)-swift.method~67ee9c.md) — Returns an array containing the pathnames for all bundle resources having the specified filename extension and residing in the resource subdirectory.
- [`paths(forResourcesOfType:inDirectory:forLocalization:)`](bundle/paths(forresourcesoftype_indirectory_forlocalization_)~48ffcd.md) — Returns an array containing the file for all bundle resources having the specified filename extension, residing in the specified resource subdirectory, and limited to global resources and those associated with the specified localization.
- [`path(forResource:ofType:inDirectory:)`](bundle/path(forresource_oftype_indirectory_)-swift.type.method~fd46cf.md) — Returns the full pathname for the resource file identified by the specified name and extension and residing in a given bundle directory.
- [`paths(forResourcesOfType:inDirectory:)`](bundle/paths(forresourcesoftype_indirectory_)-swift.type.method~7118bf.md) — Returns an array containing the pathnames for all bundle resources having the specified extension and residing in the bundle directory at the specified path.

### Finding image resources

- [`urlForImageResource(_:)`](bundle/urlforimageresource(__)~597873.md) — Returns the location of the specified image resource as an NSURL.
- [`pathForImageResource(_:)`](bundle/pathforimageresource(__)~e8cec9.md) — Returns the location of the specified image resource file.
- [`image(forResource:)`](bundle/image(forresource_)~51cd21.md) — Returns an `NSImage` instance associated with the specified name, which can be backed by multiple files representing different resolution versions of the image.

### Finding sound resources

- [`path(forSoundResource:)`](bundle/path(forsoundresource_)~c4539f.md) — Returns the location of the specified sound resource file.

### Fetching localized strings

- [`localizedString(forKey:value:table:)`](bundle/localizedstring(forkey_value_table_)~827c4c.md) — Returns a localized version of the string designated by the specified key and residing in the specified table.

### Fetching context help resources

- [`contextHelp(forKey:)`](bundle/contexthelp(forkey_)~2730a5.md) — Returns the context-sensitive help for the specified key from the bundle’s help file.

### Getting the standard bundle directories

- [`resourceURL`](bundle/resourceurl.md) — The file URL of the bundle’s subdirectory containing resource files.
- [`executableURL`](bundle/executableurl.md) — The file URL of the receiver’s executable file.
- [`privateFrameworksURL`](bundle/privateframeworksurl.md) — The file URL of the bundle’s subdirectory containing private frameworks.
- [`sharedFrameworksURL`](bundle/sharedframeworksurl.md) — The file URL of the receiver’s subdirectory containing shared frameworks.
- [`builtInPlugInsURL`](bundle/builtinpluginsurl.md) — The file URL of the receiver’s subdirectory containing plug-ins.
- [`url(forAuxiliaryExecutable:)`](bundle/url(forauxiliaryexecutable_)~da8d73.md) — Returns the file URL of the executable with the specified name in the receiver’s bundle.
- [`sharedSupportURL`](bundle/sharedsupporturl.md) — The file URL of the bundle’s subdirectory containing shared support files.
- [`appStoreReceiptURL`](bundle/appstorereceipturl.md) — The file URL for the bundle’s App Store receipt. *(deprecated)*
- [`resourcePath`](bundle/resourcepath.md) — The full pathname of the bundle’s subdirectory containing resources.
- [`executablePath`](bundle/executablepath.md) — The full pathname of the receiver’s executable file.
- [`privateFrameworksPath`](bundle/privateframeworkspath.md) — The full pathname of the bundle’s subdirectory containing private frameworks.
- [`sharedFrameworksPath`](bundle/sharedframeworkspath.md) — The full pathname of the bundle’s subdirectory containing shared frameworks.
- [`builtInPlugInsPath`](bundle/builtinpluginspath.md) — The full pathname of the receiver’s subdirectory containing plug-ins.
- [`path(forAuxiliaryExecutable:)`](bundle/path(forauxiliaryexecutable_)~796403.md) — Returns the full pathname of the executable with the specified name in the receiver’s bundle.
- [`sharedSupportPath`](bundle/sharedsupportpath.md) — The full pathname of the bundle’s subdirectory containing shared support files.

### Getting bundle information

- [`bundleURL`](bundle/bundleurl.md) — The full URL of the receiver’s bundle directory.
- [`bundlePath`](bundle/bundlepath.md) — The full pathname of the receiver’s bundle directory.
- [`bundleIdentifier`](bundle/bundleidentifier.md) — The receiver’s bundle identifier.
- [`infoDictionary`](bundle/infodictionary.md) — A dictionary, constructed from the bundle’s `Info.plist` file, that contains information about the receiver.
- [`object(forInfoDictionaryKey:)`](bundle/object(forinfodictionarykey_)~599c98.md) — Returns the value associated with the specified key in the receiver’s information property list.

### Getting localization information

- [`localizations`](bundle/localizations.md) — A list of all the localizations contained in the bundle.
- [`preferredLocalizations`](bundle/preferredlocalizations.md) — An ordered list of preferred localizations contained in the bundle.
- [`developmentLocalization`](bundle/developmentlocalization.md) — The localization for the development language.
- [`localizedInfoDictionary`](bundle/localizedinfodictionary.md) — A dictionary with the keys from the bundle’s localized property list.
- [`preferredLocalizations(from:)`](bundle/preferredlocalizations(from_)~3b8852.md) — Returns one or more localizations from the specified list that a bundle object would use to locate resources for the current user.
- [`preferredLocalizations(from:forPreferences:)`](bundle/preferredlocalizations(from_forpreferences_)~3a8752.md) — Returns locale identifiers for which a bundle would provide localized content, given a specified list of candidates for a user’s language preferences.

### Managing preservation priority for on-demand resources

- [`setPreservationPriority(_:forTags:)`](bundle/setpreservationpriority(__fortags_)~6f888f.md) — A hint to the system of the relative order for purging tagged sets of resources in the bundle. *(deprecated)*
- [`preservationPriority(forTag:)`](bundle/preservationpriority(fortag_)~724192.md) — Returns the current preservation priority for the specified tag. *(deprecated)*

### Getting classes from a bundle

- [`classNamed(_:)`](bundle/classnamed(__)~370108.md) — Returns the `Class` object for the specified name.
- [`principalClass`](bundle/principalclass.md) — The bundle’s principal class.
- [`didLoadNotification`](bundle/didloadnotification.md) — A notification that lets observers know when classes are dynamically loaded.
- [`NSLoadedClasses`](nsloadedclasses.md) — A constant used as a key for the `userInfo` dictionary of a [`didLoadNotification`](bundle/didloadnotification.md) notification that corresponds to an array of names of each class that was loaded.
- [`Bundle.DidLoadMessage`](bundle/didloadmessage.md) — A message a bundle sends when it dynamically loads a class.

### Loading code from a bundle

- [`executableArchitectures`](bundle/executablearchitectures.md) — An array of numbers indicating the architecture types supported by the bundle’s executable.
- [`preflight()`](bundle/preflight().md) — Returns a Boolean value indicating whether the bundle’s executable code could be loaded successfully.
- [`load()`](bundle/load().md) — Dynamically loads the bundle’s executable code into a running program, if the code has not already been loaded.
- [`loadAndReturnError()`](bundle/loadandreturnerror().md) — Loads the bundle’s executable code and returns any errors.
- [`unload()`](bundle/unload().md) — Unloads the code associated with the receiver.
- [`isLoaded`](bundle/isloaded.md) — The load status of a bundle.
- [Mach-O Architecture](1495005-mach-o-architecture.md) — Constants that describe the CPU types that a bundle’s executable code supports.

### Errors

- [`NSExecutableErrorMinimum`](nsexecutableerrorminimum-swift.var.md) — The beginning of the range of error codes reserved for errors related to executable files.
- [`NSExecutableNotLoadableError`](nsexecutablenotloadableerror-swift.var.md) — The executable type isn’t loadable in the current process.
- [`NSExecutableArchitectureMismatchError`](nsexecutablearchitecturemismatcherror-swift.var.md) — The executable doesn’t provide an architecture compatible with the current process.
- [`NSExecutableRuntimeMismatchError`](nsexecutableruntimemismatcherror-swift.var.md) — The executable has Objective-C runtime information that’s incompatible with the current process.
- [`NSExecutableLoadError`](nsexecutableloaderror-swift.var.md) — Executable cannot be loaded for an otherwise-unspecified reason.
- [`NSExecutableLinkError`](nsexecutablelinkerror-swift.var.md) — The executable failed due to linking issues.
- [`NSExecutableErrorMaximum`](nsexecutableerrormaximum-swift.var.md) — The end of the range of error codes reserved for errors related to executable files.

### Initializers

- [`init(URL:)`](bundle/init(url_)-16uva~cfdb06.md)
- [`init(URL:)`](bundle/init(url_)-1y93d~996087.md)
- [`init(forClass:)`](bundle/init(forclass_)~bb0a97.md)
- [`init(url:)`](bundle/init(url_)-3n9rf~c66000.md) — Returns an `NSBundle` object initialized to correspond to the specified file URL.

### Instance Methods

- [`loadAppleScriptObjectiveCScripts()`](bundle/loadapplescriptobjectivecscripts().md)
- [`localizedString(forKey:value:table:localizations:)`](bundle/localizedstring(forkey_value_table_localizations_)~a9ccdc.md) — Look up a localized string given a list of available languages.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Bundle Resources

- [`bundle()`](bundle().md) — Expands to a bundle instance that’s most likely to contain resources for the calling code.
