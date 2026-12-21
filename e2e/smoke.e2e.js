describe("search", () => {
  it("shows an app returned by the backend", async () => {
    await $("#search-bar").waitForExist();

    // Asking the backend first keeps the test independent of what this machine has installed.
    const apps = await browser.execute(() => window.__TAURI__.core.invoke("fetch_apps"));
    // Not the first app: an unfiltered list would show that one on top and pass anyway.
    const names = apps.map((app) => app.name.toLowerCase());
    const target = apps.findLast(
      (app, i) => i > 0 && names.indexOf(names[i]) === names.lastIndexOf(names[i]),
    );
    expect(target).toBeDefined();

    await $("#search-bar").setValue(target.name);

    await expect($(".result-item.active .result-title")).toHaveText(target.name);
  });
});
