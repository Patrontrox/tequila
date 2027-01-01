/** Includes the old on spelling for configurations from earlier builds. */
export function isFullPathsOn(value) {
  return ['on', 'low', 'normal', 'high', 'max'].includes(value)
}
