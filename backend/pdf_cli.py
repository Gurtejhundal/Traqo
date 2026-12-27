"""Standalone layout-aware PDF extraction bridge for traqo-server."""
import json
import sys


def main() -> int:
    data = sys.stdin.buffer.read()
    try:
        from pdf_importer import parse_pdf_document
    except ImportError:
        sys.stdout.buffer.write(
            json.dumps(
                {
                    "ok": False,
                    "status": 500,
                    "detail": "Layout-aware PDF import is not installed on the backend. Install pdfplumber.",
                }
            ).encode("utf-8")
        )
        return 0

    try:
        result = parse_pdf_document(data)
    except RuntimeError:
        sys.stdout.buffer.write(
            json.dumps(
                {
                    "ok": False,
                    "status": 500,
                    "detail": "Layout-aware PDF import is not installed on the backend. Install pdfplumber.",
                }
            ).encode("utf-8")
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
