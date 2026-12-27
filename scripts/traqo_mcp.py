# /// script
# requires-python = ">=3.11"
# dependencies = ["mcp>=1.20,<2"]
# ///
"""Read-only stdio access to the local Traqo desktop library."""
from contextlib import closing
import os
from pathlib import Path
import sqlite3
import sys

from mcp.server.fastmcp import FastMCP

server = FastMCP("Traqo")
root = Path(__file__).resolve().parents[1]


def database():
    if sys.platform == "win32":
        base = Path(os.environ["APPDATA"])
    elif sys.platform == "darwin":
        base = Path.home() / "Library/Application Support"
    else:
        base = Path(os.environ.get("XDG_CONFIG_HOME", Path.home() / ".config"))
    folder = Path(os.environ.get("TRAQO_DATA_DIR", base / "Traqo"))
    path = (folder / "roadmap.db").resolve()
    connection = sqlite3.connect(path.as_uri() + "?mode=ro", uri=True)
    connection.row_factory = sqlite3.Row
    return connection


@server.tool()
def roadmap_rules() -> str:
    """Get Traqo's instructions for writing an importable study plan."""
    return (root / "frontend/src/roadmap-rules.txt").read_text(encoding="utf-8")


@server.tool()
def list_roadmaps() -> list[dict]:
    """List local roadmap IDs and names."""
    with closing(database()) as db:
        return [dict(row) for row in db.execute(
            "SELECT id, name FROM roadmaps WHERE user_id = ? ORDER BY id DESC", ("local_owner",)
        )]


@server.tool()
def roadmap_progress(roadmap_id: int) -> list[dict]:
    """Read sections, task titles and completion for one roadmap."""
    with closing(database()) as db:
        rows = db.execute("""
            SELECT f.label AS section, t.title, t.is_done
            FROM roadmaps r JOIN timeframes f ON f.roadmap_id = r.id
            JOIN tasks t ON t.timeframe_id = f.id
            WHERE r.user_id = ? AND r.id = ? ORDER BY f.id, t.id
        """, ("local_owner", roadmap_id))
        return [dict(row) for row in rows]


if __name__ == "__main__":
    server.run(transport="stdio")
