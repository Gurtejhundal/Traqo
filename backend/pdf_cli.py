"""Standalone layout-aware PDF extraction bridge for traqo-server."""
import json
import sys


def main() -> int:
    data = sys.stdin.buffer.read()
    try:
        from pdf_importer import parse_pdf_document
    except ImportError as exc:
        sys.stdout.buffer.write(
            json.dumps(
                {
                    "ok": False,
                    "status": 500,
                    "detail": f"Layout-aware PDF import is not installed on the backend. Install pdfplumber. ({exc})",
                }
            ).encode("utf-8")
        )
        return 0

    try:
        result = parse_pdf_document(data)
    except RuntimeError as exc:
        cause = f" ({exc.__cause__})" if exc.__cause__ else ""
        detail = (
            f"Layout-aware PDF import is not installed on the backend. Install pdfplumber.{cause}"
            if "pdfplumber" in str(exc).lower()
            else f"PDF import failed: {exc}{cause}"
        )
        sys.stdout.buffer.write(
            json.dumps({"ok": False, "status": 500, "detail": detail}).encode("utf-8")
        )
        return 0
    except ValueError as exc:
        sys.stdout.buffer.write(
            json.dumps({"ok": False, "status": 400, "detail": str(exc)}).encode("utf-8")
        )
        return 0

    sys.stdout.buffer.write(
        json.dumps(
            {
                "ok": True,
                "text": result.text,
                "tasks": result.tasks,
                "outline": result.outline,
            },
            ensure_ascii=False,
        ).encode("utf-8")
    )
    sys.stdout.buffer.flush()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
