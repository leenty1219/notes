---
title: "search(text:)"
path: /documentation/swiftui/contentunavailableview/search(text:)
url: https://developer.apple.com/documentation/swiftui/contentunavailableview/search(text:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# search(text:)

*Type Method*

Creates a `ContentUnavailableView` instance that conveys a search state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func search(text: String) -> ContentUnavailableView<Label, Description, Actions>
```

## Parameters

- `text`: The search text query.

## Discussion

For example, consider the usage of this static member in *ContactsListView*:

```swift
struct ContactsListView: View {
    @ObservedObject private var viewModel = ContactsViewModel()

    var body: some View {
        NavigationStack {
            CustomSearchBar(query: $viewModel.searchText)
            List {
                ForEach(viewModel.searchResults) { contact in
                    NavigationLink {
                        ContactsView(contact)
                    } label: {
                        Text(contact.name)
                    }
                }
            }
            .navigationTitle("Contacts")
            .overlay {
                if viewModel.searchResults.isEmpty {
                    ContentUnavailableView
                        .search(text: viewModel.searchText)
                }
            }
        }
    }
}
```

## See Also

### Getting built-in unavailable views

- [`search`](search.md) — Creates a `ContentUnavailableView` instance that conveys a search state.
