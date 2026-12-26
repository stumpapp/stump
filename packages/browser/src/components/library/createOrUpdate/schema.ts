import {
	CreateLibrarySceneExistingLibrariesQuery,
	LibraryConfigInput,
	LibraryPattern,
	LibrarySettingsConfigFragment,
	LibraryType,
	LibraryViewMode,
	OrganizationMode,
	ReadingDirection,
	ReadingImageScaleFit,
	ReadingMode,
	ScaledDimensionResize,
	SupportedImageFormat,
} from '@stump/graphql'
import isValidGlob from 'is-valid-glob'
import omit from 'lodash/omit'
import { match } from 'ts-pattern'
import { z } from 'zod'

import { ILibraryContext } from '@/components/library/context'

type Library = ILibraryContext['library']

/**
 * A function to normalise paths (remove all trailing slashes)
 */
export const normalizePath = (path: string) => {
	if (path === '/' || /^[A-Za-z]:\\?$/.test(path)) return path
	else return path.replace(/[/\\]+$/, '')
}
/**
 * A function to add a single trailing slash
 */
const addTrailingSlash = (path: string) => {
	if (path.endsWith('/') || path.endsWith('\\')) return path
	else if (path.includes('/')) return path + '/'
	else return path + '\\'
}

/**
 * A helper function to convert persisted ignore rules to the form format
 */
export const toFormIgnoreRules = (ignoreRules: string[] = []) =>
	ignoreRules.map((rule) => ({
		glob: rule,
		ignore_parents: rule.match(/\/\*$/) !== null,
		ignore_subdirs: rule.match(/\*\/$/) !== null,
	}))

const imageFormatSchema = z.union([
	z.literal(SupportedImageFormat.Webp),
	z.literal(SupportedImageFormat.Jpeg),
	z.literal(SupportedImageFormat.Png),
])

const exactResize = z.object({
	mode: z.literal('exact'),
	height: z.number().int().positive(),
	width: z.number().int().positive(),
})

const scaledEventlyByFactor = z.object({
	mode: z.literal('scaleEvenlyByFactor'),
	factor: z.number().refine((value) => value > 0 && value <= 1, {
		message: 'Factor must be between 0 and 1',
	}),
})

const scaledDimension = z.object({
	mode: z.literal('scaleDimension'),
	dimension: z.enum(['HEIGHT', 'WIDTH']),
	size: z.number().int().positive(),
})

const resizeOptionsSchema = z.union([exactResize, scaledEventlyByFactor, scaledDimension])

const thumbnailConfig = z.object({
	enabled: z.boolean(),
	format: imageFormatSchema,
	quality: z
		.number()
		.int()
		.nullish()
		.refine((value) => value == undefined || (value > 0 && value <= 100), {
			message: 'Thumbnail quality must be between 0 and 100',
		}),
	resizeMethod: resizeOptionsSchema.nullish(),
})

type OrganizationFields = {
	organizationMode: OrganizationMode
	processMetadata: boolean
	oneshotsDirectory?: string | null
}

/**
 * Mirrors the server-side organization validation: metadata libraries need metadata processing
 * and cannot use a oneshots directory, and the mode cannot change once a library exists
 */
export const refineOrganization =
	(library?: Library) => (values: OrganizationFields, ctx: z.RefinementCtx) => {
		if (values.organizationMode === OrganizationMode.Metadata) {
			if (!values.processMetadata) {
				ctx.addIssue({
					code: 'custom',
					path: ['processMetadata'],
					message: 'Metadata libraries require metadata processing',
				})
			}
			if (values.oneshotsDirectory != null) {
				ctx.addIssue({
					code: 'custom',
					path: ['oneshotsDirectory'],
					message: 'Metadata libraries do not use a oneshots directory',
				})
			}
		}
		if (library && values.organizationMode !== library.config.organizationMode) {
			ctx.addIssue({
				code: 'custom',
				path: ['organizationMode'],
				message: 'Library organization cannot be changed after creation',
			})
		}
	}

/**
 * A function which builds a schema used for validating form data when creating or updating a library
 */
const buildBaseSchema = (
	existingLibraries: CreateLibrarySceneExistingLibrariesQuery['libraries']['nodes'],
	library?: Library,
) =>
	z.object({
		convertRarToZip: z.boolean(),
		defaultReadingDir: z.enum(ReadingDirection).optional(),
		defaultReadingImageScaleFit: z.enum(ReadingImageScaleFit).optional(),
		defaultReadingMode: z.enum(ReadingMode).optional(),
		description: z.string().nullable().optional(),
		generateFileHashes: z.boolean(),
		generateKoreaderHashes: z.boolean(),
		hardDeleteConversions: z.boolean(),
		watch: z.boolean(),
		ignoreRules: z.array(
			z.object({
				glob: z.string().refine(isValidGlob, { message: 'Invalid glob pattern' }),
				ignore_parents: z.boolean(),
				ignore_subdirs: z.boolean(),
			}),
		),
		organizationMode: z.enum(OrganizationMode),
		libraryPattern: z.enum(LibraryPattern),
		libraryType: z.enum(LibraryType),
		defaultLibraryViewMode: z.enum(LibraryViewMode),
		hideSeriesView: z.boolean(),
		skipBookOverview: z.boolean(),
		name: z
			.string()
			.min(1, { message: 'Library name is required' })
			.superRefine((val, ctx) => {
				// return falsy value to indicate failure.
				// If the library name is already taken -> fail
				// If the name is not changing -> pass (override the fail)
				const isTaken = existingLibraries.some((l) => l.name === val)
				const isUnchanged = library?.name === val
				if (!isTaken || isUnchanged) return

				ctx.addIssue({
					code: 'custom',
					message: `You already have a library named ${val}.`,
				})
			}),
		path: z
			.string()
			.min(1, { message: 'Library path is required' })
			.transform((val) => normalizePath(val))
			.superRefine((val, ctx) => {
				// If the path is unchanged -> pass
				// If the path is already taken -> fail
				// If the path is a parent to any other library -> fail
				// If the path is a child to any other library -> fail
				const isUnchanged = library?.path === val
				if (isUnchanged) return

				const isTaken = existingLibraries.some((l) => l.path === val)
				if (isTaken) {
					ctx.addIssue({ code: 'custom', message: 'This path is taken by an existing library' })
					return
				}

				const filteredLibraries = existingLibraries.filter((l) => l.id !== library?.id)

				const isParent = filteredLibraries.some((l) => l.path.startsWith(addTrailingSlash(val)))
				if (isParent) {
					ctx.addIssue({
						code: 'custom',
						message: 'This path is a parent directory of an existing library',
					})
					return
				}

				const isChild = filteredLibraries.some((l) => val.startsWith(addTrailingSlash(l.path)))
				if (isChild) {
					ctx.addIssue({
						code: 'custom',
						message: 'This path is a sub-directory of an existing library',
					})
					return
				}
			}),
		oneshotsDirectory: z.string().nullish(), // will be relative to path, if provided
		processMetadata: z.boolean(),
		scanAfterPersist: z.boolean(),
		tags: z
			.array(
				z.object({
					label: z.string(),
					value: z.string(),
				}),
			)
			.optional(),
		thumbnailConfig,
		oidcGroups: z.array(z.string()).nullish(),
		allowedUserIds: z.array(z.string()).nullish(),
		processThumbnailColorsEvenWithoutConfig: z.boolean(),
	})

export const buildSchema = (
	existingLibraries: CreateLibrarySceneExistingLibrariesQuery['libraries']['nodes'],
	library?: Library,
) => buildBaseSchema(existingLibraries, library).superRefine(refineOrganization(library))

export const buildReadingDefaultsSchema = (library?: Library) =>
	buildBaseSchema([], library).pick({
		defaultReadingDir: true,
		defaultReadingImageScaleFit: true,
		defaultReadingMode: true,
		defaultLibraryViewMode: true,
		hideSeriesView: true,
		skipBookOverview: true,
	})

export type CreateOrUpdateLibrarySchema = z.infer<ReturnType<typeof buildSchema>>

/**
 * A function to create the default values for the form which creates or updates a library,
 * provided an existing library (if editing)
 */
export const formDefaults = (
	library?: Library & LibrarySettingsConfigFragment,
): CreateOrUpdateLibrarySchema => ({
	convertRarToZip: library?.config.convertRarToZip ?? false,
	defaultReadingDir: library?.config.defaultReadingDir || ReadingDirection.Ltr,
	defaultReadingImageScaleFit:
		library?.config.defaultReadingImageScaleFit || ReadingImageScaleFit.Height,
	defaultReadingMode: library?.config.defaultReadingMode || ReadingMode.Paged,
	defaultLibraryViewMode: library?.config.defaultLibraryViewMode || LibraryViewMode.Series,
	hideSeriesView: library?.config.hideSeriesView ?? false,
	skipBookOverview: library?.config.skipBookOverview ?? false,
	description: library?.description,
	generateFileHashes: library?.config.generateFileHashes ?? false,
	generateKoreaderHashes: library?.config.generateKoreaderHashes ?? false,
	hardDeleteConversions: library?.config.hardDeleteConversions ?? false,
	watch: library?.config.watch ?? true,
	ignoreRules: toFormIgnoreRules(library?.config.ignoreRules || []),
	organizationMode: library?.config.organizationMode ?? OrganizationMode.Filesystem,
	libraryPattern: library?.config.libraryPattern || LibraryPattern.SeriesBased,
	libraryType: library?.config.libraryType || LibraryType.Mixed,
	name: library?.name || '',
	path: library?.path || '',
	oneshotsDirectory: library?.config.oneshotsDirectory || null,
	processMetadata: library?.config.processMetadata ?? true,
	scanAfterPersist: true,
	tags: library?.tags?.map((t) => ({ label: t.name, value: t.name.toLowerCase() })),
	thumbnailConfig: intoFormThumbnailConfig(library?.config.thumbnailConfig),
	processThumbnailColorsEvenWithoutConfig:
		library?.config.processThumbnailColorsEvenWithoutConfig ?? false,
	oidcGroups: library?.oidcGroups || [],
	allowedUserIds: [],
})

// TODO: Investigate https://the-guild.dev/graphql/codegen/plugins/typescript/typescript-validation-schema

export const intoLibraryConfigInput = (values: CreateOrUpdateLibrarySchema): LibraryConfigInput => {
	const { ignoreRules, thumbnailConfig, ...config } = omit(values, [
		'name',
		'path',
		'description',
		'tags',
		'scanAfterPersist',
		'oidcGroups',
		'allowedUserIds',
	])

	return {
		...config,
		defaultReadingDir: config.defaultReadingDir ?? ReadingDirection.Ltr,
		defaultReadingImageScaleFit: config.defaultReadingImageScaleFit ?? ReadingImageScaleFit.Height,
		defaultReadingMode: config.defaultReadingMode ?? ReadingMode.Paged,
		ignoreRules: ignoreRules.map(({ glob }) => glob),
		thumbnailConfig: intoThumbnailConfig(thumbnailConfig),
	} satisfies LibraryConfigInput
}

export const intoThumbnailConfig = (
	config: CreateOrUpdateLibrarySchema['thumbnailConfig'],
): LibraryConfigInput['thumbnailConfig'] => {
	if (!config.enabled) return null

	const converted = match(config.resizeMethod)
		.with({ mode: 'scaleEvenlyByFactor' }, ({ factor }) => {
			return {
				format: config.format,
				quality: config.quality,
				resizeMethod: {
					scaleEvenlyByFactor: {
						factor,
					},
				},
			}
		})
		.with({ mode: 'scaleDimension' }, ({ dimension, size }) => {
			return {
				format: config.format,
				quality: config.quality,
				resizeMethod: {
					scaleDimension: {
						dimension: dimension as ScaledDimensionResize['dimension'],
						size,
					},
				},
			}
		})
		.with({ mode: 'exact' }, ({ height, width }) => {
			return {
				format: config.format,
				quality: config.quality,
				resizeMethod: {
					exact: {
						height,
						width,
					},
				},
			}
		})
		.otherwise(() => {
			return {
				format: config.format,
				quality: config.quality,
				resizeMethod: null,
			}
		})

	return omit(converted, 'enabled')
}

export const intoFormThumbnailConfig = (
	config: LibrarySettingsConfigFragment['config']['thumbnailConfig'],
): CreateOrUpdateLibrarySchema['thumbnailConfig'] => {
	if (!config) {
		return {
			enabled: false,
			format: SupportedImageFormat.Webp,
			quality: undefined,
			resizeMethod: undefined,
		}
	}

	const baseConfig = {
		enabled: true,
		format: config.format,
		quality: config.quality,
	}

	if (!config.resizeMethod) {
		return baseConfig
	}

	if (config.resizeMethod.__typename === 'ScaleEvenlyByFactor') {
		return {
			...baseConfig,
			resizeMethod: {
				mode: 'scaleEvenlyByFactor',
				factor: Number(config.resizeMethod.factor),
			},
		}
	}

	if (config.resizeMethod.__typename === 'ScaledDimensionResize') {
		return {
			...baseConfig,
			resizeMethod: {
				mode: 'scaleDimension',
				dimension: config.resizeMethod.dimension,
				size: config.resizeMethod.size,
			},
		}
	}

	if (config.resizeMethod.__typename === 'ExactDimensionResize') {
		return {
			...baseConfig,
			resizeMethod: {
				mode: 'exact',
				height: config.resizeMethod.height,
				width: config.resizeMethod.width,
			},
		}
	}

	console.warn('Unknown thumbnail resize method:', config.resizeMethod)

	return baseConfig
}
