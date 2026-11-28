from __future__ import annotations

import logging
import sys

from PyQt6.QtWidgets import QApplication

from app.theme import apply_theme
from app.window import NovaWindow


def main() -> int:
    logging.basicConfig(level=logging.INFO)
    app = QApplication(sys.argv)
    app.setApplicationName("Nova Explorer")
    app.setOrganizationName("Nova")
    apply_theme(app)
    window = NovaWindow()
    window.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
