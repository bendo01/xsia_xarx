// Administrator data layer.
import { query } from '@solidjs/router';

import {
  requireAdministrator,
  loadAdministratorCounts,
  loadAdministratorInstitutionAnalytics,
  loadAdministratorSystemAnalytics,
  loadPersonStatistics,
} from '../server/administrator';
import { requireAuth } from '../server/auth';

export const getAdministratorCounts = query(async () => {
  'use server';
  requireAdministrator(await requireAuth());
  return loadAdministratorCounts();
}, 'administrator-counts');

export const getPersonStatistics = query(async () => {
  'use server';
  return loadPersonStatistics(await requireAuth());
}, 'administrator-person-statistics');

export const getAdministratorSystemAnalytics = query(async () => {
  'use server';
  return loadAdministratorSystemAnalytics(await requireAuth());
}, 'administrator-system-analytics');

export const getAdministratorInstitutionAnalytics = query(async (institutionId = '') => {
  'use server';
  return loadAdministratorInstitutionAnalytics(await requireAuth(), institutionId);
}, 'administrator-institution-analytics');
