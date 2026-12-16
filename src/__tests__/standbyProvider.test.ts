import { describe, expect, it } from 'vitest';
import { DEFAULT_FREE_TARGET_PROVIDERS, DEFAULT_STANDBY_PROVIDER } from '../../shared/constants';
import {
  DEFAULT_MODE_ROLE_ASSIGNMENTS,
  replaceModeRoleProvider,
} from '../ui/modeRoleAssignment';
import {
  activeProvidersForStandby,
  defaultSettings,
  normalizeSettings,
} from '../ui/settingsModel';

describe('optional standby provider', () => {
  it('keeps the original four providers active and DeepSeek on standby by default', () => {
    const settings = defaultSettings();

    expect(settings.standbyProvider).toBe(DEFAULT_STANDBY_PROVIDER);
    expect(activeProvidersForStandby(settings.standbyProvider)).toEqual(DEFAULT_FREE_TARGET_PROVIDERS);
    expect(settings.presentation.deepseek).toBe('chip');
  });

  it('repairs invalid standby values to DeepSeek and excludes standby from restore-open providers', () => {
    const settings = normalizeSettings({
      standbyProvider: 'not-a-provider',
      openProviders: ['chatgpt', 'deepseek'],
    });

    expect(settings.standbyProvider).toBe('deepseek');
    expect(settings.openProviders).toEqual(['chatgpt']);
  });

  it('activates DeepSeek when a core provider becomes standby and repairs its workflow seats', () => {
    const settings = normalizeSettings({
      settingsSchemaVersion: 2,
      standbyProvider: 'grok',
      modeRoles: DEFAULT_MODE_ROLE_ASSIGNMENTS,
      openProviders: ['grok', 'deepseek'],
    });

    expect(activeProvidersForStandby(settings.standbyProvider)).toEqual([
      'chatgpt',
      'claude',
      'gemini',
      'deepseek',
    ]);
    expect(settings.openProviders).toEqual(['deepseek']);
    expect(settings.presentation.grok).toBe('chip');
    expect(settings.presentation.deepseek).toBe('side');
    expect(JSON.stringify(settings.modeRoles)).not.toContain('grok');
    for (const roles of Object.values(settings.modeRoles).filter((roles) => Object.keys(roles).length === 4)) {
      expect(new Set(Object.values(roles))).toEqual(new Set(['chatgpt', 'claude', 'gemini', 'deepseek']));
    }
  });

  it('does not let a stale standby center consume the active provider center slot', () => {
    const settings = normalizeSettings({
      standbyProvider: 'grok',
      presentation: {
        chatgpt: 'side',
        claude: 'side',
        gemini: 'side',
        grok: 'center',
        deepseek: 'center',
      },
    });

    expect(settings.presentation.grok).toBe('chip');
    expect(settings.presentation.deepseek).toBe('center');
  });

  it('moves every seat owned by the newly selected standby to the previous standby', () => {
    const swapped = replaceModeRoleProvider(DEFAULT_MODE_ROLE_ASSIGNMENTS, 'grok', 'deepseek');

    expect(JSON.stringify(swapped)).not.toContain('grok');
    expect(JSON.stringify(swapped)).toContain('deepseek');
    expect(DEFAULT_MODE_ROLE_ASSIGNMENTS.debate.judge).toBe('grok');
  });
});
