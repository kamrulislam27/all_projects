from __future__ import annotations

from PyQt6.QtWidgets import QApplication

BG_MAIN = "#1E1E2E"
BG_SECONDARY = "#252538"
BG_PANEL = "#292A40"
ACCENT = "#7287FD"
TEXT_PRIMARY = "#E6E6F0"
TEXT_SECONDARY = "#A6ADC8"
BORDER = "#41415A"
SUCCESS = "#A6E3A1"
WARNING = "#F9E2AF"
ERROR = "#F38BA8"

STYLESHEET = f"""
QWidget {{
    background-color: {BG_MAIN};
    color: {TEXT_PRIMARY};
    font-family: "Segoe UI";
    font-size: 10pt;
}}
QMainWindow, QDialog {{ background-color: {BG_MAIN}; }}
QToolTip {{
    background-color: {BG_PANEL};
    color: {TEXT_PRIMARY};
    border: 1px solid {BORDER};
    padding: 4px 6px;
}}
QMenuBar {{ background-color: {BG_MAIN}; }}
QMenu {{
    background-color: {BG_PANEL};
    border: 1px solid {BORDER};
    border-radius: 6px;
    padding: 4px;
}}
QMenu::item {{ padding: 6px 18px; border-radius: 4px; }}
QMenu::item:selected {{ background-color: {ACCENT}; color: {BG_MAIN}; }}

QLineEdit {{
    background-color: {BG_SECONDARY};
    border: 1px solid {BORDER};
    border-radius: 8px;
    padding: 8px 12px;
    color: {TEXT_PRIMARY};
    selection-background-color: {ACCENT};
    selection-color: {BG_MAIN};
}}
QLineEdit:focus {{ border-color: {ACCENT}; }}

QPushButton {{
    background-color: {BG_PANEL};
    border: 1px solid {BORDER};
    border-radius: 8px;
    padding: 8px 16px;
    color: {TEXT_PRIMARY};
}}
QPushButton:hover {{ background-color: {BG_SECONDARY}; border-color: {ACCENT}; }}
QPushButton:pressed {{ background-color: {ACCENT}; color: {BG_MAIN}; }}
QPushButton:disabled {{ color: {TEXT_SECONDARY}; }}
QPushButton[type="accent"] {{
    background-color: {ACCENT};
    color: {BG_MAIN};
    border: none;
    font-weight: 600;
}}
QPushButton[type="accent"]:hover {{ background-color: #8b9dff; }}
QPushButton[type="danger"] {{ color: {ERROR}; }}
QPushButton[type="danger"]:hover {{ border-color: {ERROR}; }}

QComboBox {{
    background-color: {BG_PANEL};
    border: 1px solid {BORDER};
    border-radius: 8px;
    padding: 6px 10px;
}}
QComboBox:focus {{ border-color: {ACCENT}; }}
QComboBox::drop-down {{ border: none; width: 22px; }}
QComboBox QAbstractItemView {{
    background-color: {BG_PANEL};
    border: 1px solid {BORDER};
    selection-background-color: {ACCENT};
    selection-color: {BG_MAIN};
}}

QCheckBox {{ spacing: 8px; color: {TEXT_PRIMARY}; }}
QCheckBox::indicator {{
    width: 16px; height: 16px;
    border: 1px solid {BORDER};
    border-radius: 4px;
    background-color: {BG_SECONDARY};
}}
QCheckBox::indicator:checked {{ background-color: {ACCENT}; border-color: {ACCENT}; }}

QTreeWidget, QTreeView {{
    background-color: {BG_SECONDARY};
    border: none;
    border-right: 1px solid {BORDER};
    font-size: 10pt;
}}
QTreeView::item {{ padding: 6px; }}
QTreeView::item:hover {{ background-color: {BG_PANEL}; }}
QTreeView::item:selected {{ background-color: {ACCENT}; color: {BG_MAIN}; }}
QTreeView::branch {{ background-color: {BG_SECONDARY}; }}

QTableView {{
    background-color: {BG_MAIN};
    alternate-background-color: {BG_SECONDARY};
    gridline-color: transparent;
    border: none;
    selection-background-color: {BG_PANEL};
    selection-color: {TEXT_PRIMARY};
    font-size: 10pt;
}}
QTableView::item {{ padding: 6px; border-bottom: 1px solid #222231; }}
QHeaderView::section {{
    background-color: {BG_PANEL};
    color: {TEXT_SECONDARY};
    border: none;
    border-bottom: 1px solid {BORDER};
    padding: 8px 10px;
    font-weight: 600;
}}
QHeaderView::section:hover {{ color: {ACCENT}; }}

QStatusBar {{
    background-color: {BG_PANEL};
    color: {TEXT_SECONDARY};
    border-top: 1px solid {BORDER};
}}
QStatusBar::item {{ border: none; }}

QProgressBar {{
    background-color: {BG_SECONDARY};
    border: 1px solid {BORDER};
    border-radius: 6px;
    height: 8px;
}}
QProgressBar::chunk {{ background-color: {ACCENT}; border-radius: 6px; }}

QScrollBar:vertical {{ background: {BG_MAIN}; width: 10px; margin: 0; }}
QScrollBar::handle:vertical {{ background: {BORDER}; border-radius: 5px; min-height: 24px; }}
QScrollBar::handle:vertical:hover {{ background: {ACCENT}; }}
QScrollBar::add-line:vertical, QScrollBar::sub-line:vertical {{ height: 0; }}
QScrollBar:horizontal {{ background: {BG_MAIN}; height: 10px; margin: 0; }}
QScrollBar::handle:horizontal {{ background: {BORDER}; border-radius: 5px; min-width: 24px; }}
QScrollBar::handle:horizontal:hover {{ background: {ACCENT}; }}
QScrollBar::add-line:horizontal, QScrollBar::sub-line:horizontal {{ width: 0; }}

LabelLogo {{ font-size: 15pt; font-weight: 700; color: {ACCENT}; letter-spacing: 1px; }}
LabelSecondary {{ color: {TEXT_SECONDARY}; }}
LabelSuccess {{ color: {SUCCESS}; }}
LabelWarning {{ color: {WARNING}; }}
LabelError {{ color: {ERROR}; }}
Panel {{
    background-color: {BG_PANEL};
    border: 1px solid {BORDER};
    border-radius: 10px;
}}
Breadcrumb {{ color: {TEXT_SECONDARY}; font-size: 9pt; }}
"""


def apply_theme(app: QApplication) -> None:
    app.setStyleSheet(STYLESHEET)
