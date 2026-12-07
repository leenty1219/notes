---
title: "Commands"
path: /documentation/swiftui/commands
url: https://developer.apple.com/documentation/swiftui/commands
kind: protocol
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# Commands

*Protocol*

Conforming types represent a group of related commands that can be exposed to the user via the main menu on macOS and key commands on iOS.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
@MainActor @preconcurrency protocol Commands
```

## Mentioned in

- [Building and customizing the menu bar with SwiftUI](building-and-customizing-the-menu-bar-with-swiftui.md)

## Overview

A type conforming to this protocol inherits `@preconcurrency @MainActor` isolation from the protocol if the conformance is included in the type’s base declaration:

```swift
struct MyCustomType: Transition {
    // `@preconcurrency @MainActor` isolation by default
}
```

Isolation to the main actor is the default, but it’s not required. Declare the conformance in an extension to opt out of main actor isolation:

```swift
extension MyCustomType: Transition {
    // `nonisolated` by default
}
```

## Topics

### Implementing commands

- [`body`](commands/body-swift.property.md) — The contents of the command hierarchy.
- [`Body`](commands/body-swift.associatedtype.md) — The type of commands that represents the body of this command hierarchy.

## Relationships

### Conforming Types

- [`CommandGroup`](commandgroup.md) — Groups of controls that you can add to existing command menus.
- [`CommandMenu`](commandmenu.md) — Command menus are stand-alone, top-level containers for controls that perform related, app-specific commands.
- [`EmptyCommands`](emptycommands.md) — An empty group of commands.
- [`EmptyView`](emptyview.md) — A view that doesn’t contain any content.
- [`Group`](group.md) — A type that collects multiple instances of a content type — like views, scenes, or commands — into a single unit.
- [`ImportFromDevicesCommands`](importfromdevicescommands.md) — A built-in set of commands that enables importing content from nearby devices.
- [`InspectorCommands`](inspectorcommands.md) — A built-in set of commands for manipulating inspectors.
- [`SidebarCommands`](sidebarcommands.md) — A built-in set of commands for manipulating window sidebars.
- [`TextEditingCommands`](texteditingcommands.md) — A built-in group of commands for searching, editing, and transforming selections of text.
- [`TextFormattingCommands`](textformattingcommands.md) — A built-in set of commands for transforming the styles applied to selections of text.
- [`ToolbarCommands`](toolbarcommands.md) — A built-in set of commands for manipulating window toolbars.
- [`TupleContent`](tuplecontent.md) — Content created from a tuple of content to be treated as siblings.

## See Also

### Defining commands

- [`commands(content:)`](scene/commands(content_)~0fd3ab.md) — Adds commands to the scene.
- [`commandsRemoved()`](scene/commandsremoved().md) — Removes all commands defined by the modified scene.
- [`commandsReplaced(content:)`](scene/commandsreplaced(content_)~68b361.md) — Replaces all commands defined by the modified scene with the commands from the builder.
- [`CommandMenu`](commandmenu.md) — Command menus are stand-alone, top-level containers for controls that perform related, app-specific commands.
- [`CommandGroup`](commandgroup.md) — Groups of controls that you can add to existing command menus.
- [`CommandsBuilder`](commandsbuilder.md) — Constructs command sets from multi-expression closures. Like `ContentBuilder`, it supports up to ten expressions in the closure body.
- [`CommandGroupPlacement`](commandgroupplacement.md) — The standard locations that you can place new command groups relative to.
