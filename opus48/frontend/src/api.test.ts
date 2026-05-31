import { describe, expect, it, vi, beforeEach } from "vitest";
import { api } from "./api";

describe("api client", () => {
  beforeEach(() => {
    vi.restoreAllMocks();
  });

  it("posts to the correct endpoint and returns JSON", async () => {
    const fetchMock = vi.fn().mockResolvedValue({
      ok: true,
      json: async () => ({ projects: [{ key: "ABC", id: "1", name: "ABC", enabled: true, lastSynced: null }] }),
    });
    vi.stubGlobal("fetch", fetchMock);

    const res = await api.projectsList();
    expect(fetchMock).toHaveBeenCalledWith("/api/projects.list", expect.objectContaining({ method: "POST" }));
    expect(res.projects[0].key).toBe("ABC");
  });

  it("throws with the server error message on non-2xx", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue({
        ok: false,
        statusText: "Bad Request",
        json: async () => ({ error: { code: "VALIDATION", message: "bad project" } }),
      }),
    );
    await expect(api.sqlExecute("X", "SELECT 1")).rejects.toThrow("bad project");
  });
});
