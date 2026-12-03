/**
 * Wire the search input to the (debounced) search callback.
 * Keyboard navigation lives in searchView.ts.
 */
export function setupSearchBar(
  inputElement: HTMLInputElement,
  onSearch: (query: string) => void,
) {
  inputElement.addEventListener("input", () => {
    onSearch(inputElement.value.trim());
  });
}
