/*
 * Copyright © 2009-2020 Frictional Games
 * 
 * This file is part of Amnesia: The Dark Descent.
 * 
 * Amnesia: The Dark Descent is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version. 

 * Amnesia: The Dark Descent is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 * 
 * You should have received a copy of the GNU General Public License
 * along with Amnesia: The Dark Descent.  If not, see <https://www.gnu.org/licenses/>.
 */

#ifndef HPL_TEXTURE_H
#define HPL_TEXTURE_H

#include "graphics/GraphicsTypes.h"
#include "resources/ResourceBase.h"

namespace hpl {

	class iLowLevelGraphics;
	class cBitmap;

	struct OhplTexIo {
		int type, usage, filter, wrap[3], compareMode, compareFunc, animMode, pixelFormat;
		unsigned downLevel;
		int memory;
		cVector3l size, minSize;
		float frameTime, aniso;
		bool useMips, srgb, compressed;
	};
	static_assert(sizeof(OhplTexIo) == 84, "OhplTexIo layout");

	extern "C" {
	OhplTexIo* ohpl_texstate_new(int type, int usage);
	void ohpl_texstate_free(OhplTexIo*);
	}

	class iTexture : public iResourceBase, public iFrameBufferAttachment
	{
	public:
		iTexture(const tString& asName, const tWString& asFullPath, eTextureType aType, eTextureUsage aUsage, iLowLevelGraphics* apLowLevelGraphics)
			: iResourceBase(asName,asFullPath,0),
				mpLowLevelGraphics(apLowLevelGraphics),
				mpState(ohpl_texstate_new(aType, aUsage))
		{}

		iTexture(const iTexture&) = delete;
		iTexture& operator=(const iTexture&) = delete;
		virtual ~iTexture(){ ohpl_texstate_free(mpState); }

		bool Reload(){ return false;}
		void Unload(){}
		void Destroy(){}

		virtual bool CreateFromBitmap(cBitmap* pBmp)=0;
		virtual bool CreateAnimFromBitmapVec(std::vector<cBitmap*> *avBitmaps)=0;
		virtual bool CreateCubeFromBitmapVec(std::vector<cBitmap*> *avBitmaps)=0;
		virtual bool CreateFromRawData(const cVector3l &avSize,ePixelFormat aPixelFormat, unsigned char *apData)=0;
		
		virtual void SetRawData(	int alLevel, const cVector3l& avOffset, const cVector3l& avSize, 
									ePixelFormat aPixelFormat, void *apData)=0;

		virtual void Update(float afTimeStep)=0;

		inline ePixelFormat GetPixelFormat() const { return (ePixelFormat)mpState->pixelFormat;}
		
		inline const cVector3l& GetSize() const { return mpState->size;}
		inline int GetWidth() const { return mpState->size.x;}
		inline int GetHeight() const { return mpState->size.y;}
		inline int GetDepth() const { return mpState->size.z;}

		inline cVector2f GetSizeFloat2D() const { return cVector2f((float)mpState->size.x, (float)mpState->size.y);}
		inline cVector2l GetSizeInt2D() const { return cVector2l(mpState->size.x, mpState->size.y);}

		virtual void SetFilter(eTextureFilter aFilter)=0;
		virtual void SetAnisotropyDegree(float afX)=0;
		eTextureFilter GetFilter(){ return (eTextureFilter)mpState->filter;}
		float GetAnisotropyDegree(float afX){ return mpState->aniso;}
		
		virtual void SetWrapS(eTextureWrap aMode)=0;
		virtual void SetWrapT(eTextureWrap aMode)=0;
		virtual void SetWrapR(eTextureWrap aMode)=0;
		virtual void SetWrapSTR(eTextureWrap aMode)=0;

		eTextureWrap GetWrapS(){ return (eTextureWrap)mpState->wrap[0];}
		eTextureWrap GetWrapT(){ return (eTextureWrap)mpState->wrap[1];}
		eTextureWrap GetWrapR(){ return (eTextureWrap)mpState->wrap[2];}

		virtual void SetCompareMode(eTextureCompareMode aMode)=0;
		virtual void SetCompareFunc(eTextureCompareFunc aFunc)=0;
		virtual void SetRedFromAlpha(bool abX)=0;

		eTextureCompareMode GetCompareMode(){ return (eTextureCompareMode)mpState->compareMode;}
		eTextureCompareFunc GetCompareFunc(){ return (eTextureCompareFunc)mpState->compareFunc;}


		virtual void AutoGenerateMipmaps()=0;

		int GetMemorySize(){ return mpState->memory;}

		void SetFrameTime(float afX){ mpState->frameTime = afX;}
		float GetFrameTime(){ return mpState->frameTime;}

		eTextureAnimMode GetAnimMode() { return (eTextureAnimMode)mpState->animMode;}
		void SetAnimMode(eTextureAnimMode aMode) {mpState->animMode = aMode;};

		eTextureUsage GetUsage(){ return (eTextureUsage)mpState->usage; }
		eTextureType GetType(){ return (eTextureType)mpState->type;}
		
		void SetUseMipMaps(bool abX){mpState->useMips = abX;}
		bool UsesMipMaps(){ return mpState->useMips; }

		bool IsCompressed(){ return mpState->compressed; }
		
		void SetSizeDownScaleLevel(unsigned int alLevel){mpState->downLevel = alLevel;}
		void SetMinLevelSize(const cVector2l& avSize){ mpState->minSize = avSize;}

		eFrameBufferAttachment GetFrameBufferAttachmentType(){ return eFrameBufferAttachment_Texture;}
		
		virtual bool HasAnimation()=0;
		virtual void NextFrame()=0;
		virtual void PrevFrame()=0;
		virtual float GetT()=0;
		virtual float GetTimeCount()=0;
		virtual void SetTimeCount(float afX)=0;
		virtual int GetCurrentLowlevelHandle()=0;

		virtual bool GetRawPixelsRGBAFloat(std::vector<float> &avOut)=0;

		void SetsRGB(bool abX){ mpState->srgb = abX; }
		bool GetsRGB(){ return mpState->srgb; }

		float GetAnisotropy() const { return mpState->aniso; }
		unsigned int GetSizeDownScaleLevel() const { return mpState->downLevel; }
		const cVector3l& GetMinLevelSize() const { return mpState->minSize; }

	protected:
		void SetAnisotropyBase(float afX){ mpState->aniso = afX; }
		void SetFilterBase(eTextureFilter aFilter){ mpState->filter = aFilter; }
		void SetWrapBase(eTextureWrap aS, eTextureWrap aT, eTextureWrap aR){ mpState->wrap[0] = aS; mpState->wrap[1] = aT; mpState->wrap[2] = aR; }
		void SetCompareBase(eTextureCompareMode aMode, eTextureCompareFunc aFunc){ mpState->compareMode = aMode; mpState->compareFunc = aFunc; }
		void SetPixelFormatBase(ePixelFormat aFormat){ mpState->pixelFormat = aFormat; }
		void SetMemorySizeBase(int alSize){ mpState->memory = alSize; }
		void SetSizeBase(const cVector3l& avSize){ mpState->size = avSize; }
		void SetCompressedBase(bool abX){ mpState->compressed = abX; }
		OhplTexIo* State(){ return mpState; }

		iLowLevelGraphics* mpLowLevelGraphics;

	private:
		OhplTexIo* mpState;
	};
};
#endif // HPL_TEXTURE_H
