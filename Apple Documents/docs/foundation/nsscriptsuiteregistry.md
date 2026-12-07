---
title: "NSScriptSuiteRegistry"
path: /documentation/foundation/nsscriptsuiteregistry
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSScriptSuiteRegistry

*Class*

The top-level repository of scriptability information for an app at runtime.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class NSScriptSuiteRegistry
```

## Overview

Scriptability information specifies the terminology available for use in scripts that target an application. It also provides information, used by AppleScript and by Cocoa, about how support for that terminology is implemented in the application. This information includes descriptions of the scriptable object classes in an application and of the commands the application supports.

There are two standard formats for supplying scriptability information: the older script suite format, consisting of a script suite file and one or more script terminology files, and the newer scripting definition (or sdef) format, consisting of a single sdef file.

There is one instance of `NSScriptSuiteRegistry` per scriptable application. This registry object collects scriptability information when the application first needs to respond to an Apple event for which Cocoa hasn’t installed a default event handler. It then creates one instance of  [`NSScriptClassDescription`](nsscriptclassdescription.md) for each object class and one instance of [`NSScriptCommandDescription`](nsscriptcommanddescription.md) for each command class, and installs a command handler for each command.

When a user executes an AppleScript script, Apple events are sent to the targeted application. Using the information stored in the registry object, Cocoa automatically converts incoming Apple events into script commands (based on [`NSScriptCommand`](nsscriptcommand.md) or a subclass) that manipulate objects in the application.

The public methods of `NSScriptSuiteRegistry` are used primarily by Cocoa’s built-in scripting support. You should not need to create a subclass of `NSScriptSuiteRegistry`.

For information on scriptability information formats, loading of scriptability information, and related topics, see “Scriptability Information” in [Overview of Cocoa Support for Scriptable Applications](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_about_apps/SAppsAboutApps.html#//apple_ref/doc/uid/TP40001976) in [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164).

## Topics

### Getting and Setting the Shared Instance

- [`setShared(_:)`](nsscriptsuiteregistry/setshared(__)~5553fd.md) — Sets the single, shared instance of `NSScriptSuiteRegistry` to `registry`.
- [`shared()`](nsscriptsuiteregistry/shared().md) — Returns the single, shared instance of `NSScriptSuiteRegistry`, creating it first if it doesn’t exist.

### Getting Suite Information

- [`suite(forAppleEventCode:)`](nsscriptsuiteregistry/suite(forappleeventcode_)~509235.md) — Returns the name of the suite definition associated with the given four-character Apple event code, `code`.
- [`suiteNames`](nsscriptsuiteregistry/suitenames.md) — Returns the names of the suite definitions currently loaded by the application.

### Getting and Registering Class Descriptions

- [`classDescriptions(inSuite:)`](nsscriptsuiteregistry/classdescriptions(insuite_)~86546b.md) — Returns the class descriptions contained in the suite identified by `suiteName`.
- [`classDescription(withAppleEventCode:)`](nsscriptsuiteregistry/classdescription(withappleeventcode_)~49d977.md) — Returns the class description associated with the given four-character Apple event code, `code`.
- [`register(_:)`](nsscriptsuiteregistry/register(__)-9aplw~ea696b.md) — Registers class description `classDescription` for use by Cocoa’s built-in scripting support by storing it in a per-suite internal dictionary under the class name.

### Getting and Registering Command Descriptions

- [`commandDescriptions(inSuite:)`](nsscriptsuiteregistry/commanddescriptions(insuite_)~2d9f8f.md) — Returns the command descriptions contained in the suite identified by `suiteName`.
- [`commandDescription(withAppleEventClass:andAppleEventCode:)`](nsscriptsuiteregistry/commanddescription(withappleeventclass_andappleeventcode_)~2cfe80.md) — Returns the command description identified by a suite’s four-character Apple event code of the class (`eventClass`) and the four-character Apple event code of the command (`commandCode`).
- [`register(_:)`](nsscriptsuiteregistry/register(__)-5mq91~fe1a7e.md) — Registers command description `commandDesc` for use by Cocoa’s built-in scripting support by storing it in a per-suite internal dictionary under the command name.

### Getting Other Suite Information

- [`aeteResource(_:)`](nsscriptsuiteregistry/aeteresource(__)~1b98fb.md) — Returns an `NSData` object that contains data in `'aete'` resource format describing the scriptability information currently known to the application.
- [`appleEventCode(forSuite:)`](nsscriptsuiteregistry/appleeventcode(forsuite_)~a03e57.md) — Returns the Apple event code associated with the suite named `suiteName`, such as `‘core’` for the Core suite.
- [`bundle(forSuite:)`](nsscriptsuiteregistry/bundle(forsuite_)~c8cb3c.md) — Returns the bundle containing the suite-definition property list (extension `.scriptSuite`) identified by `suiteName`.

### Loading Suites

- [`loadSuite(with:from:)`](nsscriptsuiteregistry/loadsuite(with_from_)~ac771c.md) — Loads the suite definition encapsulated in `dictionary`; previously, this suite definition was parsed from a `.scriptSuite` property list contained in a framework or in `bundle`.
- [`loadSuites(from:)`](nsscriptsuiteregistry/loadsuites(from_)~497768.md) — Loads the suite definitions in bundle `aBundle`, invoking [`loadSuite(with:from:)`](nsscriptsuiteregistry/loadsuite(with_from_)~ac771c.md) for each suite found.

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

### Script Dictionary Description

- [`NSScriptClassDescription`](nsscriptclassdescription.md) — A scriptable class that a macOS app supports.
- [`NSClassDescription`](nsclassdescription.md) — An abstract class that provides the interface for querying the relationships and properties of a class.
- [`NSScriptCommandDescription`](nsscriptcommanddescription.md) — A script command that a macOS app supports.
