// Premium Design Tokens for CloudFusion
export const designTokens = {
  colors: {
    dark: {
      background: '#0B0D14',
      surface: '#111521',
      surfaceElevated: '#171C2B',
      surfaceHover: '#1D2435',
      primary: '#635BFF',
      primaryHover: '#5148E5',
      secondary: '#3B82F6',
      success: '#10B981',
      warning: '#F59E0B',
      danger: '#EF4444',
      info: '#38BDF8',
      textPrimary: '#F8FAFC',
      textSecondary: '#94A3B8',
      textMuted: '#64748B',
      border: '#252C3D',
    },
    light: {
      background: '#FFFFFF',
      surface: '#F1F5F9',
      surfaceElevated: '#E2E8F0',
      surfaceHover: '#CBD5E1',
      primary: '#635BFF',
      primaryHover: '#5148E5',
      secondary: '#3B82F6',
      success: '#10B981',
      warning: '#F59E0B',
      danger: '#EF4444',
      info: '#38BDF8',
      textPrimary: '#0F172A',
      textSecondary: '#475569',
      textMuted: '#64748B',
      border: '#E2E8F0',
    },
  },
  spacing: {
    xs: '0.25rem', // 4px
    sm: '0.5rem',  // 8px
    md: '1rem',    // 16px
    lg: '1.5rem',  // 24px
    xl: '2rem',    // 32px
    '2xl': '3rem', // 48px
  },
  borderRadius: {
    sm: '0.375rem',   // 6px
    md: '0.5rem',     // 8px
    lg: '0.75rem',    // 12px
    xl: '1rem',       // 16px
    full: '9999px',
  },
  shadows: {
    sm: '0 1px 2px 0 rgb(0 0 0 / 0.05)',
    md: '0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1)',
    lg: '0 10px 15px -3px rgb(0 0 0 / 0.1), 0 4px 6px -4px rgb(0 0 0 / 0.1)',
    xl: '0 20px 25px -5px rgb(0 0 0 / 0.1), 0 8px 10px -6px rgb(0 0 0 / 0.1)',
  },
  transition: {
    fast: '150ms ease-in-out',
    normal: '250ms ease-in-out',
    slow: '350ms ease-in-out',
  },
};

export type ColorScheme = 'dark' | 'light';

export const themeColors: Record<ColorScheme, typeof designTokens.colors.dark> = {
  dark: designTokens.colors.dark,
  light: designTokens.colors.light,
};
