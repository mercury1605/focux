describe("search", () => {
  it("shows an app returned by the backend", async () => {
    // Asking the backend first keeps the test independent of what this machine has installed.
    const apps = await browser.execute(() => window.__TAURI__.core.invoke("fetch_apps"));
    expect(apps.length).toBeGreaterThan(0);

    const { name } = apps[0];
    await $("#search-bar").setValue(name);

    await expect($(".result-item.active .result-title")).toHaveText(name);
  });
});
